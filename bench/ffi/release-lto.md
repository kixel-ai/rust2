# Wheel host LTO benchmark

Run [release_lto.py](release_lto.py) from the repository root. Each arm gets a fresh directory.
The benchmark copies the native stand-in at the checkout's [MoQ pin](../../moq.toml), making
only the mux module and its direct dependency optional. Both variants keep networking, Tokio
and hang. This estimates the cost of a second large binding until the shipping facade exists.
It leaves the nightly stand-in alone.

Use the packaging tools from [bindings.yml](../../.github/workflows/bindings.yml), including
rustup for the second compiler that checks static archive coexistence. On Apple Silicon with
Nix, install the wheel tool in a local environment and put rustup and Apple's tools beside it so the
dev shell still selects Cargo and rustc. The two compilers rustup manages live under .tmp.

```sh
nix shell nixpkgs#uv --command uv venv --python 3.13 .tmp/tools
nix shell nixpkgs#uv --command uv pip install --python .tmp/tools/bin/python delocate==0.13.0
ln -s "$(nix shell nixpkgs#rustup --command which rustup)" .tmp/tools/bin/rustup
for tool in xcrun otool lipo install_name_tool codesign; do ln -s /usr/bin/$tool .tmp/tools/bin/; done
export RUSTUP_HOME="$PWD/.tmp/rustup"
.tmp/tools/bin/rustup toolchain install 1.98.1 --profile minimal --component llvm-tools
.tmp/tools/bin/rustup toolchain install 1.96.0 --profile minimal
for arm in mixed thin; do
    nix develop --command quest gate bash -ec '
        export PATH="$PWD/.tmp/tools/bin:$PATH"
        unset SDKROOT DEVELOPER_DIR
        export DEVELOPER_DIR=$(/usr/bin/xcode-select -p)
        export SDKROOT=$(/usr/bin/xcrun --show-sdk-path)
        export CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER=/usr/bin/clang
        python3 -I bench/ffi/release_lto.py ".tmp/$1" "$1"
    ' bash "$arm" || break
done
```

On Windows run each Python command under `mise exec -- quest gate` with delvewheel and
both x86_64 MSVC and GNU installed. Linux x86_64 needs the workflow's Zig and auditwheel
tools. Keep the same checkout for both arms. Repeat each arm in a second checkout and
compare its dist directory with the first using `cargo run --locked -q -p rust2-pack -- same FIRST SECOND`.
Compare bytes within a profile. Keep the release workflow's consumers and checks in place.

The script runs outside the 120-minute job limit. It times staging, export and Build separately.
Build includes repair, archive isolation and coexistence. Child CPU on Unix excludes work in
external daemons. It checks the host's own API, so setup, other hosts' API merges, uploads,
queueing and downstream consumers need separate measurements. Keep both
`export/target-*/cargo-timings/` and `export/default/target-*/cargo-timings/`.
The two Python/JVM pairs each share their own target directory. C uses the all directory.
The Swift/Go archive has its own directory and deployment floor on Apple, and Go uses GNU
on Windows. Moving either the reduced pair or the independent archive to its own runner
preserves those reuse boundaries. Splitting out C could lose reuse.

Mixed inherits fat LTO and one codegen unit except for Apple's C and Swift/Go builds,
which force ThinLTO and 16 units to preserve dead stripping. Thin changes just the inherited
LTO setting, keeping the archive overrides and MSVC reproducibility flags. Fresh directories
do not measure incremental ThinLTO cache reuse.

## Wheel speed

Run the existing warmed Python benchmark on one unpacked native wheel at a time.
On macOS the Callgrind hooks do nothing. Use the checkout's Python runtime alongside
the generated bindings. The final command checks the all wheel with the release consumer.

```sh
cat > .tmp/hooks.c <<'C'
#include "hooks.h"
bool hooks_init(const char *bench) { return false; }
void hooks_start(void) {}
void hooks_stop(const char *name) {}
C
cat > .tmp/consumer.sh <<'SH'
set -eu
dir="$PWD/.tmp/$1"
python="$PWD/.tmp/tools/bin/python"
cc -shared -I ffi/moq/bench .tmp/hooks.c -o "$dir/hooks.dylib"
for variant in all default; do
    dest="$dir/$variant"
    mkdir "$dest"
    cp ffi/py/runtime/std.py "$dest/rust2_std.py"
    for wheel in "$dir"/dist/wheels/moq_ffi_bindings-* "$dir"/dist/wheels/moq_ffi_native_"$variant"-*; do
        unzip -q "$wheel" -d "$dest"
    done
    PYTHONPATH="$dest" "$python" ffi/moq/bench/export.py "$dir/hooks.dylib" >"$dir/$variant.txt"
done
PYTHONPATH="$dir/all" "$python" -P ffi/moq/moq.py
SH
nix develop --command quest gate bash .tmp/consumer.sh mixed
nix develop --command quest gate bash .tmp/consumer.sh thin
```

## Apple Silicon, 2026-12-17

Apple M5 Pro, macOS 27.2.1, Rust 1.98.1, CPython 3.13.18, delocate 0.13.0,
MoQ [ad55afde](https://github.com/moq-dev/moq/commit/ad55afde10fea23363751fe1b1426b4db38b6864).
One run per arm, thin first. An earlier wheel linked Nix libiconv requiring macOS 14
and failed repair. Both runs below use Apple's linker and pass the macOS 11 check.

| Build | Mixed seconds | Thin seconds | Mixed glue seconds | Thin glue seconds |
| --- | ---: | ---: | ---: | ---: |
| all Python | 477.8 | 278.5 | 352.3 | 194.5 |
| all JVM | 255.6 | 245.1 | 254.7 | 244.2 |
| default Python | 176.5 | 153.4 | 171.9 | 117.1 |
| default JVM | 164.1 | 112.6 | 163.5 | 112.0 |
| C | 118.2 | 209.2 | 84.1 | 178.5 |
| Swift/Go | 78.2 | 134.2 | 48.3 | 81.5 |
| Entire Build including packaging | 1303.6 | 1178.2 | | |
| Build child CPU | 2543.3 | 2864.7 | | |

Each row uses Cargo's total time and the moq-ffi-ffi library unit in its HTML report.
Both JVM builds rebuilt five units each, reusing 333 for all and 298 for default.
C reused 107 units in thin and zero in mixed. The separate default Python build had
277 mbx hits in mixed and 304 in thin. The two Apple archives used the same profiles
in both arms but had 84 mbx hits each in mixed and zero in thin. Their glue times
also varied substantially. These are observations on a shared machine, with no evidence
of a persistent LLVM cache. The 125 s wall saving and 321 s CPU increase include that noise.

Moving only Swift/Go off the critical path would leave about 1225 s mixed or 1044 s thin.
Running default Python/JVM separately too leaves about 885 s or 778 s. These estimates
subtract the measured independent Cargo times, keeping all packaging on the main job.
Summed Build runner time stays 1304 s or 1178 s before duplicated setup and transfers.
Export took 7.6 s mixed and 8.4 s thin. API staging ran separately (14 s and 83 s).
No hosted setup, queue or downstream consumer elapsed time is included. The local numbers
cannot establish a safe hosted timeout. Keep the current profile and job layout until
hosted measurements show the need for a cut.

| Shipped file | Mixed bytes | Thin bytes |
| --- | ---: | ---: |
| all wheel | 16,480,544 | 16,796,346 |
| default wheel | 11,815,229 | 11,983,123 |
| all JVM library | 40,091,888 | 42,813,472 |
| default JVM library | 27,961,312 | 30,231,424 |
| C tarball | 48,681,611 | 48,679,555 |
| Swift/Go archive | 520,735,600 | 520,721,608 |

| Warm Python case | Mixed all | Thin all | Mixed default | Thin default |
| --- | ---: | ---: | ---: | ---: |
| Call, ns | 41.1 | 41.5 | 53.4 | 50.5 |
| Ready frame read/write, ns | 516.7 | 494.5 | 542.5 | 850.8 |
| 1024-byte frames, MB/s | 1811 | 1771 | 1615 | 1546 |

Both all wheels passed the Python consumer. One warmed round per wheel is too little
to establish speed equivalence. Both native wheels grew under ThinLTO, as did the JVM
libraries. The default JVM library grew 8.1%. Keep the byte comparison between
independent builds of each profile before considering a release change.

## Linux x86_64, 2026-12-17

AMD Ryzen 9 9950X, Rust 1.98.1, CPython 3.13.17, same MoQ revision as Apple.
One Build per arm, mixed first. The original benchmark copy used the stand-in's
absolute dependency paths. For independent rebuilds the script now writes them
relative to the facade so [the packaging link](../../ffi/release/README.md#reproducible-builds)
can give both checkouts the same Cargo paths.

```sh
nix shell nixpkgs#uv nixpkgs#rustup --command bash -ec '
    uv venv --python 3.13 .tmp/tools
    ln -s "$(command -v rustup)" .tmp/tools/bin/rustup
    uv pip install --python .tmp/tools/bin/python auditwheel==6.8.2 patchelf==0.17.2.4 cargo-zigbuild==0.24.1 ziglang==0.17.1
'
for arm in mixed thin; do
    nix develop --command quest gate bash -ec '
        export PATH="$PWD/.tmp/tools/bin:$PATH"
        python -I bench/ffi/release_lto.py ".tmp/$1" "$1"
    ' bash "$arm" || exit 1
done
```

| Build | Mixed seconds | Thin seconds |
| --- | ---: | ---: |
| all Python | 632 | 380 |
| all JVM | 413 | 214 |
| default Python | 281 | 157 |
| default JVM | 247 | 138 |
| C | 443 | 293 |
| Go | 346 | 170 |
| Entire Build including packaging | 2435.6 | 1419.8 |
| Build child CPU | 2474.6 | 2507.0 |

Cargo reported the six invocation times to whole seconds. Thin saved 16m56s
wall (42%) and used 32 more child CPU seconds (1.3%). Both first Python builds
had zero mbx hits. Default Python had 304 mixed and 276 thin. API staging
(106.9 s mixed, 7.5 s thin) and export (7.2 s, 7.0 s) are outside Build.
The host was shared, including a separate rebuild during the thin arm.

| Shipped file | Mixed bytes | Thin bytes |
| --- | ---: | ---: |
| all wheel | 17,899,257 | 18,188,950 |
| default wheel | 12,910,795 | 12,992,847 |
| all JVM library | 41,558,896 | 43,926,616 |
| default JVM library | 29,052,792 | 31,006,128 |
| C tarball | 40,559,514 | 42,077,685 |
| Go archive | 79,075,162 | 85,629,300 |

Both all wheels passed the Python consumer. After the smoke runs above, repeat
the warmed benchmark five times, alternating which arm goes first each round.
Use the wall column and take the median of each case.

```sh
nix develop --command quest gate bash -ec '
    for round in 1 2 3 4 5; do
        arms="mixed thin"
        if (( round % 2 == 0 )); then arms="thin mixed"; fi
        for arm in $arms; do
            for variant in all default; do
                dir="$PWD/.tmp/$arm"
                PYTHONPATH="$dir/$variant" .tmp/tools/bin/python ffi/moq/bench/export.py "$dir/hooks.dylib" >"$dir/$variant.$round.txt"
            done
        done
    done
'
```

| Warm Python median | Mixed all | Thin all | Mixed default | Thin default |
| --- | ---: | ---: | ---: | ---: |
| Call, ns | 70.7 | 72.2 | 71.0 | 70.5 |
| Ready frame read/write, ns | 777.4 | 800.6 | 772.2 | 767.9 |
| 1024-byte frames, MB/s | 1078 | 1058 | 1107 | 1060 |

Thin's median frame throughput fell 1.9% for all and 4.2% for default.
The ranges overlap (857–1095 vs 793–1124 MB/s for all, 1048–1136 vs
638–1104 for default). These runs establish neither a speedup nor equivalence.

### Independent mixed rebuild

Two checkouts with separate MoQ trees, API extraction, exports and Cargo target
directories produced **22 byte-identical release files** with relative facade paths.
Both used the same compiler, shared mbx and Nix's SOURCE_DATE_EPOCH (1980-01-01).
Run the mixed command above in each checkout at the same relative depth, sequentially
because of the packaging link. Then run
`cargo run --locked -q -p rust2-pack -- same FIRST/.tmp/mixed/dist SECOND/.tmp/mixed/dist`.
Here a single gate covering both runs reached its 55-minute deadline during the second
static build. Running the second checkout's Build again with its own export and a
fresh output directory completed the comparison. No output from the first checkout
was copied into the second.

## Hosted wheel jobs, 2026-12-17

Dispatch the [mixed](https://github.com/kixel-ai/rust2/actions/runs/49967680021)
and [thin](https://github.com/kixel-ai/rust2/actions/runs/49968006667) benchmark
commits on separate refs with `gh workflow run nightly.yml --ref BRANCH`.
Each ran only the MoQ stand-in matrix with the same optional mux dependency as
the local study. The benchmark refs allowed 240 minutes to observe any overrun
of the production 120-minute cap. Only thin set CARGO_PROFILE_RELEASE_LTO=thin
in Build. Both used uncolored Cargo output after the initial
[mixed](https://github.com/kixel-ai/rust2/actions/runs/49966082600) and
[thin](https://github.com/kixel-ai/rust2/actions/runs/49966211248) API steps
read ANSI-colored duplicate markers as part of feature names. The packager now
turns off color on the tree command it parses.

| Job | Wall | Build | Outside Build | Spare to 120m |
| --- | ---: | ---: | ---: | ---: |
| [Apple mixed](https://github.com/kixel-ai/rust2/actions/runs/49967680021/job/154024731986) | 86m46s | 78m04s | 8m42s | 33m14s |
| [Apple thin](https://github.com/kixel-ai/rust2/actions/runs/49968006667/job/154025719164) | 64m34s | 56m38s | 7m56s | 55m26s |
| [Windows mixed](https://github.com/kixel-ai/rust2/actions/runs/49967680021/job/154024732150) | 99m51s | 89m22s | 10m29s | 20m09s |
| [Windows thin](https://github.com/kixel-ai/rust2/actions/runs/49968006667/job/154025719185) | 50m20s | 44m07s | 6m13s | 69m40s |

Seconds per Cargo invocation / seconds in the moq-ffi-ffi library unit, including
linking. Download the four timing artifacts linked in the column headings with
`gh run download RUN -n moq-ffi-timings-HOST` (HOST is apple-darwin or windows).
Sort the six dated HTML reports by filename, including the two under default.
Read Total time and the duration of the moq-ffi-ffi entry with empty target
in UNIT_DATA. The other entries include build scripts.

| Build | [Apple mixed](https://github.com/kixel-ai/rust2/actions/runs/49967680021/artifacts/17082856706) | [Apple thin](https://github.com/kixel-ai/rust2/actions/runs/49968006667/artifacts/17082695842) | [Windows mixed](https://github.com/kixel-ai/rust2/actions/runs/49967680021/artifacts/17083393646) | [Windows thin](https://github.com/kixel-ai/rust2/actions/runs/49968006667/artifacts/17081490222) |
| --- | ---: | ---: | ---: | ---: |
| all Python | 1399.4 / 1062.5 | 942.1 / 645.5 | 1271.8 / 938.0 | 667.8 / 447.3 |
| all JVM | 811.6 / 806.9 | 535.3 / 530.3 | 877.2 / 875.9 | 401.9 / 401.1 |
| default Python | 744.8 / 463.0 | 543.5 / 253.1 | 843.1 / 525.1 | 425.1 / 230.7 |
| default JVM | 389.0 / 386.4 | 238.9 / 236.8 | 494.8 / 493.6 | 225.7 / 225.0 |
| C | 623.8 / 404.7 | 517.3 / 339.8 | 811.3 / 808.5 | 384.4 / 382.6 |
| Swift/Go or GNU Go | 637.6 / 379.9 | 550.4 / 330.4 | 990.4 / 667.5 | 494.9 / 290.0 |

In both profiles Apple JVM reused 333 units for all and 298 for default.
Windows reused 331 and 296, and C reused 330. The static targets had zero
fresh units. The largest dependency in all Python, moq-net, took 289/254 s
on Apple and 285/188 s on Windows (mixed/thin). On both hosts glue accounts
for nearly the entire JVM build even after switching profiles.

### Decision

Keep the mixed profile and job layout. Thin saved 22m12s on Apple and 49m31s
on Windows, but every measured native wheel and JVM library grew, and the
Linux Go archive grew 8.3%. Neither mixed job reached the cap. A single pair
of runs on shared runners cannot establish tail latency. Moving only the
independent static invocations to parallel jobs would leave about 76m08s on
Apple and 83m21s on Windows, subtracting Cargo time alone. That saves no
aggregate compile time and adds setup, queueing and transfers. Revisit the
split if the actual shipping facade uses up that margin.

### Matrix completion

Both [mixed](https://github.com/kixel-ai/rust2/actions/runs/49967680021/job/154068367583)
and [thin](https://github.com/kixel-ai/rust2/actions/runs/49968006667/job/154057826105)
failed agreement after all 11 builds succeeded. The same ten hosts agreed in
each arm. Windows had a different digest in both. Comparing Intel macOS and
Windows thin exports showed only the Python and Kotlin contract constants
differing among hashed files ([investigation](https://github.com/kixel-ai/rust2/issues/1993)).
The native consumers were skipped. Elapsed time to the last required consumer
is therefore unavailable for both arms.

Use the Actions jobs API with per_page=100. Sum completed_at minus started_at
for every non-skipped MoQ job, including failures. For elapsed time subtract
the earliest start from the named job's finish, including queue delays.

| 21 jobs run per arm | Mixed | Thin |
| --- | ---: | ---: |
| Runner time including failed agreement | 8h26m09s | 7h00m50s |
| First start to last wheel host | 1h54m33s | 1h28m17s |
| First start to web consumer (only consumer run) | 12m20s | 11m07s |
| First start to last job (Swift packaging) | 2h10m48s | 1h46m29s |

### After the LF fix, 2026-12-18

Repeat with the [mixed workflow](https://github.com/kixel-ai/rust2/commit/8ba7a71fa1f863d342317082832c5e883c67d771)
and [thin override](https://github.com/kixel-ai/rust2/commit/6efdcbfeff0ba450d776ae469068748e3bcb9388)
on separate temporary refs. These runs kept forced Cargo color and relocated
parsed TOML paths because the Windows stand-in uses literal strings.

| Wheel job | Wall | Build | Outside Build | Spare to 120m |
| --- | ---: | ---: | ---: | ---: |
| [Apple mixed](https://github.com/kixel-ai/rust2/actions/runs/50251848756/job/154995784777) | 50m07s | 44m46s | 5m21s | 69m53s |
| [Apple thin](https://github.com/kixel-ai/rust2/actions/runs/50252549857/job/154998373441) | 77m55s | 68m15s | 9m40s | 42m05s |
| [Windows mixed](https://github.com/kixel-ai/rust2/actions/runs/50251848756/job/154995784649) | 81m12s | 72m55s | 8m17s | 38m48s |
| [Windows thin](https://github.com/kixel-ai/rust2/actions/runs/50252549857/job/154998373466) | 84m01s | 73m13s | 10m48s | 35m59s |

Both hosts reversed the previous wall-time ranking. The mixed jobs still fit,
and the two pairs give no consistent speed advantage for the larger thin builds.

Use the jobs API with `filter=all&per_page=100` to count each non-skipped job
once by name, start and finish. GitHub copies successful jobs under new IDs on rerun. The [first thin Linux ARM job](https://github.com/kixel-ai/rust2/actions/runs/50252549857/job/154998373440)
could not reach index.crates.io. Its 2m33s count toward runner time. Elapsed
time includes the wait for the failed-job rerun and cannot isolate LTO cost.

All 11 builds agreed on the binding digest and SBOM in
[mixed](https://github.com/kixel-ai/rust2/actions/runs/50251848756/job/155038098751)
and [thin](https://github.com/kixel-ai/rust2/actions/runs/50252549857/job/155084259223).
Web, Python, C, JVM, Android and Swift consumers passed in both.

| Observed matrix cost | Mixed | Thin |
| --- | ---: | ---: |
| Jobs run, including failures | 38 | 39 |
| Runner time | 8h41m00s | 8h31m13s |
| Last consumer run (Swift), elapsed from first start | [2h02m07s](https://github.com/kixel-ai/rust2/actions/runs/50251848756/job/155046389303) | [3h22m36s](https://github.com/kixel-ai/rust2/actions/runs/50252549857/job/155093925959) |

[Mixed](https://github.com/kixel-ai/rust2/actions/runs/50251848756/job/155038290137)
and [thin](https://github.com/kixel-ai/rust2/actions/runs/50252549857/job/155084486178)
failed Go packaging. The modules unpacked to 609,005,903 and 643,386,075 bytes respectively, above Go's
500 MiB cap. Neither run includes the five Go consumers. The [complete matrix](#complete-matrix-2026-12-22)
ran them once the [split modules](multi-package.md#split-go-modules) fit.

## Complete matrix, 2026-12-22

The [mixed](https://github.com/kixel-ai/rust2/commit/546114e3bc6c672df87970f087a5499714d0d5a4)
and [thin](https://github.com/kixel-ai/rust2/commit/83fb624091a20b21fd3dce178970747d26602008)
benchmark commits run only the MoQ stand-in, with every package and check `main` has and
its 120-minute cap. They sit on `main` at
[90aba2e](https://github.com/kixel-ai/rust2/commit/90aba2e4c4ffee51059a98696cba96b55f3f8856)
plus [#2158](https://github.com/kixel-ai/rust2/pull/2158), without which the Linux C
consumers do not compile. To repeat, rebase one onto `main`, push it to a `bench/` ref
and run `gh workflow run nightly.yml --ref BRANCH`.

The [Go module run](https://github.com/kixel-ai/rust2/actions/runs/51010413081) earlier that
day took 56m49s on Apple and 83m08s on Windows, but built no JVM libraries, so only four of
the six builds per host.

| Wheel job | Wall | Build | Outside Build | Spare to 120m |
| --- | ---: | ---: | ---: | ---: |
| [Apple mixed](https://github.com/kixel-ai/rust2/actions/runs/51116855501/job/157862930033) | 63m46s | 57m45s | 6m01s | 56m14s |
| [Apple thin](https://github.com/kixel-ai/rust2/actions/runs/51140552607/job/157945200029) | 57m39s | 48m36s | 9m03s | 62m21s |
| [Windows mixed](https://github.com/kixel-ai/rust2/actions/runs/51116855501/job/157862930091) | 79m16s | 70m21s | 8m55s | 40m44s |
| [Windows thin](https://github.com/kixel-ai/rust2/actions/runs/51140552607/job/157945199711) | 81m01s | 70m44s | 10m17s | 38m59s |

Every job passed in both runs, including all consumers. Totals count each job as
[above](#matrix-completion).

| Complete matrix, 43 jobs | [Mixed](https://github.com/kixel-ai/rust2/actions/runs/51116855501) | [Thin](https://github.com/kixel-ai/rust2/actions/runs/51140552607) |
| --- | ---: | ---: |
| Runner time | 9h41m36s | 9h16m17s |
| First start to last wheel host | 1h33m09s | 1h34m51s |
| First start to last consumer (Swift) | [2h09m12s](https://github.com/kixel-ai/rust2/actions/runs/51116855501/job/157937249516) | [2h12m50s](https://github.com/kixel-ai/rust2/actions/runs/51140552607/job/158019257501) |

Thin started while mixed's last four jobs ran, so its iOS simulator build queued for 7m20s.
That build finished 55 minutes before the last one, so the elapsed time is unaffected.

Seconds per Cargo invocation / seconds in the glue unit, as [above](#hosted-wheel-jobs-2026-12-17):

| Build | Apple mixed | Apple thin | Windows mixed | Windows thin |
| --- | ---: | ---: | ---: | ---: |
| all Python | 853.5 / 661.8 | 967.7 / 681.5 | 963.9 / 711.0 | 1025.8 / 711.2 |
| all JVM | 747.8 / 742.5 | 456.7 / 452.3 | 668.1 / 666.9 | 647.7 / 646.1 |
| default Python | 569.0 / 347.5 | 372.3 / 201.9 | 634.6 / 403.0 | 663.4 / 367.2 |
| default JVM | 311.2 / 309.7 | 187.4 / 185.7 | 391.8 / 390.7 | 349.7 / 348.2 |
| C | 402.2 / 254.1 | 399.5 / 273.0 | 627.2 / 624.4 | 591.2 / 588.1 |
| Swift/Go or GNU Go | 512.5 / 343.1 | 470.1 / 311.5 | 868.2 / 626.4 | 883.6 / 574.6 |

| Shipped file | Mixed bytes | Thin bytes | Change |
| --- | ---: | ---: | ---: |
| Apple all wheel | 16,787,989 | 17,166,203 | +2.3% |
| Apple default wheel | 11,993,533 | 12,212,442 | +1.8% |
| Apple all JVM library | 41,745,728 | 44,768,272 | +7.2% |
| Apple default JVM library | 29,093,888 | 31,656,288 | +8.8% |
| Windows all wheel | 19,511,107 | 19,670,495 | +0.8% |
| Windows default wheel | 13,710,212 | 13,726,664 | +0.1% |
| Windows all JVM library | 55,381,504 | 56,846,336 | +2.6% |
| Windows default JVM library | 39,588,864 | 40,475,648 | +2.2% |
| Windows C archive | 50,055,637 | 51,747,507 | +3.4% |
| Linux x86_64 all wheel | 18,189,468 | 18,503,730 | +1.7% |
| Linux x86_64 all JVM library | 42,938,136 | 45,483,600 | +5.9% |
| Linux x86_64 Go archive | 94,117,106 | 103,998,106 | +10.5% |
| Nine Go modules, unpacked | 825,793,740 | 874,259,572 | +5.9% |

Apple's C and Swift/Go archives use ThinLTO in both arms. Their static libraries kept the same size.

### Outcome

Keep the mixed profile and job layout. Across the three mixed runs, which are not one
controlled series, Apple took 50 to 87 minutes and Windows 79 to 100, so the narrowest
margin seen is 20 minutes. Neither host needs a cut to fit. Thin used 25 minutes less
runner time here but finished 3m38s later, and it grows the shipped libraries.
Splitting out the static build would take about 14 minutes off the Windows job for the
price of another runner's setup.

One layout change could shorten the elapsed time without adding compile time. The Swift
package needs only the Apple builds but waits for the whole matrix, and its consumer finished
last in both runs. Starting it after the Apple builds would have ended the mixed run at about
1h53m42s, 15m30s sooner. This is arithmetic on the job times above, not a measured run.

These runs predate [Python's direct glue](https://github.com/kixel-ai/rust2/pull/2152). For
reproducibility, the API fixture is
[rebuilt byte for byte](multi-package.md#split-go-modules) with the same packager. The MoQ
packages here were built once per arm.
