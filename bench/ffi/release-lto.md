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
compare its dist directory with the first using `python3 -I ffi/release/package.py same FIRST SECOND`.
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
