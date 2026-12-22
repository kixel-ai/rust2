# Build-speed benchmark

`just bench` measures Rust build time on the pinned projects and build configurations in [corpus.toml](corpus.toml).
CI ([bench.yml](../../.github/workflows/bench.yml)) runs on manual dispatch at `main`
on the `public` runners, which share their host with other jobs.
The group admits only allowlisted workflows at `main`, so workflow changes must land
before they can be measured. The workflow must never gain a `workflow_call` trigger,
since the group would trust its jobs regardless of the calling workflow.
The runners expose user-space performance counters without a privileged workflow step.
Instruction counts hold under that shared load; wall time and CPU time get noisier.
The `jobs-frontend` variant uses 32 threads to match this host's 32 logical CPUs.
Every build-speed change here states its effect with its numbers.

```bash
just bench                                    # everything; takes hours
just bench --variant baseline --runs 1        # a quick smoke test
just bench --corpus moq --variant baseline --variant mold
```

The Rust runner enters the `build-bench` dev shell itself, which holds only what the benchmark runs: the stable toolchain, a pinned nightly, hyperfine, cargo-nextest, measureme and, on Linux, mold, wild and perf. Standalone compiler and Vango experiments use `build-experiments` for their additional trace tools.
Results land in `target/bench/results/`, newest at `target/bench/results/latest/report.md`.
Checkouts and builds live in a locked, private slot under `/var/tmp/rust2-bench-<uid>-<slot>/` with their own `CARGO_HOME`, since cargo reads every `.cargo/config.toml` above the directory it runs in and a user-level one (such as `build.incremental = false`) would change what is measured.
The run also ignores the caller's `CARGO*`, `RUSTC*`, `RUSTDOC*`, `RUSTUP*`, and `RUSTFLAGS` variables, and `CI` and `TF_BUILD`, which make newer cargo skip incremental compilation.

## Corpus

- **moq** builds `moq-relay`, which pulls in moq-net and the QUIC stack. Its crypto is on rind, which is pure Rust, so it compiles no C: the run fails if any crate in its build gains a `links` key or pulls in cc or cmake, while pure-Rust build scripts stay allowed.
The corpus uses [moq.toml](../../moq.toml)'s `build_rev`, independent of the FFI and Nix benchmarks.
Bump a pin in its own change, since numbers on either side of it do not compare.

## Scenarios

- `check`: a clean `cargo check`.
- `build`: a clean debug `cargo build`, dependencies included.
- `edit-leaf`: rebuild after a body edit in a crate nothing else in the build depends on.
- `edit-hub`: the same edit in a crate most of the build depends on (moq-net in moq).
- `edit-sync`: rebuild after an edit to the body of a sync function the build calls, in a module of the hub (moq: `goaway::Producer::send`, which moq-relay calls to drain a session).
- `edit-async`: the same in an `async fn` (moq: `Session::closed`, which moq-relay awaits, a wrapper over the sync `poll_closed`).
- `test-build`: a clean build of the corpus's tests with `cargo nextest run --no-run`, as CI builds them with a cold cache.
- `test-run`: run those tests, already built.
- `test-edit`: rebuild the tests after the hub edit, as CI does when its compilation cache serves every dependency.

The leaf and hub edits rewrite a marker function appended to the crate root, which nothing calls; the body edits rewrite a statement at the top of the body that prints a fresh number.
Either way every run changes code that reaches codegen and moves no other line.
A body edit's timed run goes on until the program runs the edited code: the corpus's `exercise` script ([moq-relay.sh](moq-relay.sh) for moq) starts two moq-relays joined over a Unix socket, drains one with SIGTERM, and stops at the first marker either prints.
A marker from an earlier build counts as a wrong result (`stale`), and none within 30 seconds as `none`; the report counts both, and how long the run took of the edit's time.
The body edits run only on a corpus that names them and only for the variants that list them: cargo rebuilds the same crates for them as for `edit-hub`, so they set apart only the levers that skip work inside an edit, such as patching the changed functions into a linked program and relinking without rebuilding.
The test scenarios run only on a corpus that names its tests (moq: every workspace crate `moq-relay` builds) and only for the variants that list them, since a test build costs more than `build`.
They build without incremental compilation, as CI does.
A test run runs every test even when some fail, and the report lists how many failed, since a failed test can end sooner than a passing one.
Before the timed runs, each variant does one untimed clean build that warms the disk cache and logs any failure.
Each timed run starts after a `sync`: on CI's 16 GiB runners, writing back the dirty pages that earlier runs left made the edits it overlapped about 10% slower.
An edit can still read its target directory back from disk when it follows every other variant's builds, since four of moq's (2.9 GB each) fill what those runners cache; each variant gets at most two such runs, and the trimmed mean drops the slowest.
Over 21 CI runs since the sync, the controls' change had an RMS of 1.3% on `edit-leaf` and 1.4% on `edit-hub`, against 1.9% on `check` and 1.6% on `build`.

## Variants

A variant is a toolchain plus rustflags and cargo config.
Each is compared against its `base`, run in the same job: the levers on stable against `baseline`, the nightly ones against `nightly`, except `panic-abort`'s against `nightly-skip`.
The `control` variants repeat their base, so their change is the run's noise floor: an A/A control.
Timed runs interleave the variants and rotate which goes first each round, so drift over a long job spreads across all of them.
To measure a new build-speed change, add a variant whose base is the configuration it improves on.

The `mostly-unused` variant enables Cargo's unstable profile hint and sets
`profile.dev.package."*".hint-mostly-unused=true`, so it hints only dependencies
outside the workspace, leaving moq's own crates unchanged.
It compares against `nightly`; [the bare-metal run](#reference-report-on-bare-metal) measured it slower, so no recommendation follows.

The `panic-abort` variant runs `build`, the two edits, and the test scenarios against `nightly-skip`, which is `nightly` without `kio-macros` (with `nightly-skip-control` as its A/A control); see [their own section](#panic-abort-for-dev-and-tests).
A variant's `skip` key drops whole `--flag=value` arguments from its scenarios, as `panic-abort` drops `--package=kio-macros`, and must equal its base's.

Blaze is no variant: the two that measured its pre-rename commit `d4f6027` (then named ra-jit) were removed on 2026-11-29, and [their results stay as history](#blaze-before-its-rename). Current Blaze no longer ships Linux x86-64 archives and fails on `moq-relay`.
Nor is [rustd](#rustd), an open-source daemon of the same design, which refuses moq-relay too.

The report shows wall time (trimmed mean, and mean ± standard deviation), CPU time and its change against the base, retired instructions, and peak RSS.
Both `just bench` and `just bench-nix` take time and RSS from hyperfine and sum retired user instructions from `perf stat --no-scale` across all core types, including child processes.
A busy host adds an occasional slow run, which on an edit of a few seconds can move a mean by over 10%, so the change against a base compares trimmed means, which drop each variant's fastest and slowest run; CPU time and instructions are trimmed means too.
Instructions barely move with machine load, so they are the signal on a busy machine, where wall time is only a smoke test; they read `n/a` where the host exposes no performance counters.
No threshold is set: the numbers inform a decision, they do not gate one.

## Reference report on bare metal

The nightly job and the [Blaze job](#blaze-before-its-rename) (then ra-jit, since removed) were measured on 2026-11-24 by a `bench.yml` dispatch at `main` ([run](https://github.com/kixel-ai/rust2/actions/runs/45450542634), rust2 [`963b34a`](https://github.com/kixel-ai/rust2/commit/963b34a692984a46eecaedc4d83218969da680d6)) on the `nixos` runner: a Ryzen 9 5900XT (32 CPUs, 63 GiB), the three jobs one after another, each holding the host lease.
The stable job (mold and wild) comes from [its own section](#mold-and-wild-on-a-quiet-host), since it ran on a loaded host in that run.
Rows are the trimmed-mean wall time in seconds, then the change against the base in wall time, CPU time, and retired instructions, from moq's `check`, `build`, and edits, 3 runs each (edits 5).
Instructions are the signal here: the harness runs bash as the benchmarked program, which keeps hyperfine's counters, and Blaze's daemon is the one row without them.

The controls repeat their base, so their change is the noise floor.
In the nightly job it is small: wall -0.1%, +0.5%, +0.4%, and -0.6%, CPU +1%, +0.4%, -0.1%, and 0%, instructions +0.1% at most.

| scenario | variant | wall | wall change | CPU change | instructions change |
| --- | --- | ---: | ---: | ---: | ---: |
| check | nightly | 24.8 | base | base (137.5 s) | base (437.4G) |
| check | jobs-frontend | 16.4 | -34.1% | +90.7% | +4.6% |
| check | cranelift | 24.8 | -0.2% | -3.9% | -4.6% |
| check | cache-proc-macros | 25 | +0.5% | +1.5% | +0.2% |
| check | mostly-unused | 25.8 | +3.8% | +22.6% | +17.7% |
| build | nightly | 35.2 | base | base (225.9 s) | base (764.8G) |
| build | jobs-frontend | 24.2 | -31.1% | +80.5% | +3.4% |
| build | cranelift | 33.8 | -3.8% | -17.1% | -16.5% |
| build | cache-proc-macros | 35.4 | +0.8% | +0.1% | +0.1% |
| build | mostly-unused | 39.8 | +13.1% | +6.6% | +10.1% |
| edit-leaf | nightly | 2.28 | base | base (3.98 s) | base (11.6G) |
| edit-leaf | jobs-frontend | 2.37 | +3.7% | +40.8% | +3.3% |
| edit-leaf | cranelift | 2.27 | -0.5% | -8.7% | -1.5% |
| edit-leaf | cache-proc-macros | 2.24 | -1.9% | -1.3% | -6.6% |
| edit-leaf | mostly-unused | 2.6 | +13.8% | +7.9% | +7.9% |
| edit-hub | nightly | 6.91 | base | base (10.8 s) | base (40G) |
| edit-hub | jobs-frontend | 7.06 | +2.3% | +75.1% | +6% |
| edit-hub | cranelift | 6.82 | -1.3% | -3.5% | +1.1% |
| edit-hub | cache-proc-macros | 6.52 | -5.5% | -3.5% | -6.5% |
| edit-hub | mostly-unused | 7.56 | +9.5% | +10.2% | +10.1% |
| test-build | nightly | 63.5 | base | base (626.4 s) | base (2028.7G) |
| test-build | cranelift | 57.8 | -8.9% | -17.9% | -19.6% |
| test-run | nightly | 16.9 | base | base (281.6 s) | base (774.5G) |
| test-run | cranelift | 22.8 | +35.1% | +38.1% | +43.2% |
| test-edit | nightly | 44.7 | base | base (275.7 s) | base (1020.3G) |
| test-edit | cranelift | 40.7 | -8.8% | -25.5% | -28% |

What it shows:

- `jobs-frontend=32` is the one lever far outside the noise: a cold `check` or `build` takes 31 to 34% less wall time for 80 to 91% more CPU time but only 3 to 5% more instructions, so the extra CPU time is threads waiting, not work.
  An edit gains nothing (+2 to +4% wall for 41 to 75% more CPU).
  It buys speed on an idle 32-CPU host and costs where CPUs are shared: on 4 vCPUs the same flag at 8 measured oversubscription (+15.4% CPU, no win). It stays out of moq's CI, at most an opt-in for a developer's own machine.
- `mostly-unused` is no win: 8 to 18% more instructions on every scenario, `build` +13.1% wall. It stays out of moq's `.cargo/config.toml`.
- cache-proc-macros does nothing on `check` and `build` (+0.2% and +0.1% instructions) and saves 6.5% of the instructions of both edits, which wall and CPU time (-1.9 to -5.5% and -1.3 to -3.5%) hardly show. The earlier run's +30.9% `edit-hub` wall was a stalled run. It needs a nightly compiler, so no setting follows.
- cranelift cuts `build` 16.5% of instructions (17.1% of CPU, 3.8% of wall) and `test-build` 19.6% (8.9% of wall), but `test-run` costs 43.2% more and 58 of 6379 tests fail (nightly: 1). Added up as CI runs them, a cold build and run saves 2% of instructions and 0.5% of CPU, and a warm one (`test-edit` and `test-run`) costs 2.7% more instructions and 6.6% more CPU, so [the earlier recommendation](#cranelift-for-moqs-ci) stands.
- mold and wild: see [their own section](#mold-and-wild-on-a-quiet-host).
- Blaze `d4f6027`, on its own job (24 minutes): edits 95.1 to 98.3% faster when the daemon builds them (a lower bound for the marker edits, which compile nothing), `build` +44.5% wall and +236.9% CPU (the daemon built 0 of 3, with no reason given), and every `edit-async` run handed to cargo for the `parsed_values_given` reason [under Blaze before its rename](#blaze-before-its-rename) (+75% wall, +1469.1% CPU).

No setting is recommended for moq's `.cargo/config.toml`: no lever is both cost-free and clear of the noise.

### Mold and wild on a quiet host

Measured on 2026-11-25 by a `bench.yml` dispatch at `main` ([run](https://github.com/kixel-ai/rust2/actions/runs/45629535072), rust2 [`d637bba`](https://github.com/kixel-ai/rust2/commit/d637bba57b9a8b4e7940d92b328edf37edba0c3a)), dispatched while `nixos` ran no agent session, `pullfrog-*` container, or other job; samples every 5 minutes through the stable job showed none start.
Its baseline `check` took 135.1 CPU-s for 438.8G instructions, as the nightly job's 137.5 s for 437.4G did, so the host was quiet.
The control moved wall time +0%, -0.4%, -15.9%, and -0.8% on `check`, `build`, `edit-leaf`, and `edit-hub`, and CPU time +0.4% to +1.9%.
`edit-leaf` is the noisy one: its baseline and control runs fall in two groups, 2.5 to 2.7 s and 3.0 to 4.2 s.

| scenario | variant | wall | wall change | CPU change | instructions change |
| --- | --- | ---: | ---: | ---: | ---: |
| check | baseline | 23.7 | base | base (135.1 s) | base (438.8G) |
| check | mold | 28.4 | +19.5% | +7.2% | +1.5% |
| check | wild | 23.7 | -0.2% | -2.8% | +0.1% |
| build | baseline | 35.7 | base | base (227.2 s) | base (807.1G) |
| build | mold | 38.5 | +8% | +5.5% | +0.9% |
| build | wild | 35.3 | -1.1% | -2.6% | +0.1% |
| edit-leaf | baseline | 3.47 | base | base (3.8 s) | base (12.6G) |
| edit-leaf | mold | 4.57 | +31.7% | -43% | +8.6% |
| edit-leaf | wild | 2.67 | -23.1% | -42.6% | +5.6% |
| edit-hub | baseline | 7.34 | base | base (10.8 s) | base (42G) |
| edit-hub | mold | 8.04 | +9.5% | -15.5% | +2.7% |
| edit-hub | wild | 7.53 | +2.6% | -15.2% | +1.7% |

Neither linker belongs in moq's `.cargo/config.toml`:

- mold is slower on every scenario, by 8 to 32% of wall time.
- wild ties the baseline on `check` and `build` and loses 2.6% on `edit-hub`, so its -17.8% and -37.7% on `edit-hub` in the loaded runs did not reproduce on a quiet host.
  Its one gain is `edit-leaf`, -23.1% against a control that moved -15.9%; its fastest run beats the baseline's by 0.31 s (12%), a hint inside the noise, not a win.
- Both cut the edits' CPU time by 15 to 43%, but not their wall time.

## panic-abort for dev and tests

Variant `panic-abort` (`profile.dev.panic` and `profile.test.panic` set to `"abort"`, with cargo's `-Z panic-abort-tests`), against `nightly-skip`, in the `moq panic-abort` job of [bench.yml](../../.github/workflows/bench.yml).
They baseline vango's panic=abort mode (`vango/README.md`); [vango's third-party opt-level default](#third-party-opt-level-in-vango) is measured against stock `dev` instead, since moq rejected `-Z panic-abort-tests`.

Measured on 2026-12-10 on `fedora` (Ryzen 9 9950X, 32 CPUs), at the moq pin, 2 runs each, through `quest gate`, on this branch's tree before the `nightly-skip` variants were committed (it ran `panic-abort` against `nightly` and a temporary `nightly-skip` of the committed definition, so no main commit reproduces it exactly; the committed variants run the same commands). The host was shared with other agents: load average 32.5 at the start, 32.1 at the end, and up to 75 earlier in the session, so wall time is noise (up to 2×) and retired instructions are the signal; they moved under 1% between runs.
Instructions are in billions, against `nightly-skip` (`nightly` without `kio-macros`, below), so both sides of every row build and run the same 6361 tests; the skip does not change the `build` or edit commands (their arguments never name `kio-macros`, which every variant still compiles as a host proc macro), so `nightly`'s numbers are the same.

| scenario | `nightly-skip` | `panic-abort` | change |
| --- | ---: | ---: | ---: |
| build | 760.5G | 706.4G | -7.1% |
| edit-leaf | 11.4G | 11.2G | -2.0% |
| edit-hub | 39.6G | 39.2G | -1.0% |
| test-build | 1995.1G | 2174.6G | +9.0% |
| test-run | 781.9G | 782.1G | 0% |
| test-edit | 1015.3G | 814.1G | -19.8% |

- Added up as CI runs them (without the unwind lane the 31 failures need, and without `kio-macros`' tests), a cold build and run (`test-build` + `test-run`) costs 6.5% more instructions, and a warm one (`test-edit` + `test-run`) saves 11.2%. Peak RSS falls 8% on `test-build` and `test-edit` (3537 to 3262 MiB and 3487 to 3227 MiB), and is unchanged on `test-run` (174 MiB), whose drop from `nightly`'s 355 MiB is `kio-macros` alone.
- A `panic-abort-no-unwind-tables` variant (the same plus `-C force-unwind-tables=no`) measured within 0.1% of `panic-abort` on every scenario in the same runs, so it was dropped.
- A clean build gains little because the graph splits. Cargo shares one build of a crate between the host (build scripts, proc macros) and the target when their profiles match; with the target on `panic = "abort"` and the host on unwind, `cargo test --unit-graph` for `moq-net`, `moq-relay`, and `moq-tokio` counts 768 units against 512 (712 builds against 456, 361 of them abort), so 256 units are built twice, once for the host and once for the target. The savings sit in the workspace crates: the non-incremental `test-edit` (CI's cache-served rebuild, `CARGO_INCREMENTAL=0`) falls 19.8%, as the 2026-12-09 spike's non-incremental -17.3% workspace rebuild did, while the incremental `edit-leaf` and `edit-hub` fall only 2.0% and 1.0%, so a developer's incremental loop gains almost nothing. Proc macros and build scripts must unwind, so no profile removes the duplication; vango's cache serves those host units, which `package."*"` overrides no longer reach, across the fleet.
- `kio-macros`, a proc-macro crate, cannot build its lib test under abort (rustc: "the linked panic runtime `panic_unwind` is not compiled with this crate's panic strategy `abort`"), so `panic-abort` and `nightly-skip` skip it. Skipping it makes `nightly-skip` 1.2% cheaper on `test-build` and 3.1% on `test-run` than `nightly`; `test-edit` is unchanged by the skip.
- 31 of 6361 tests fail under `-Z panic-abort-tests` (`nightly`: 1 of 6379, `nightly-skip`: none). They are not all unwinding-dependent:
  - 8 fail in `test-env`, moq's helper that re-runs the test binary as a child: libtest's own subprocess mode leaves "the child ran no test named main" (kio's `paused_runtimes_own_their_anchors` and 7 `moq-relay` `config::tests`).
  - 1 more is the same kind: `moq-relay`'s `shutdown_signal::a_failed_startup_leaves_the_signals_alone` re-runs its own test binary with `--exact` as a child and sees it die with SIGTERM instead of exiting normally.
  - 2 fail at an unexpected error whose cause was not traced: `moq-relay`'s `bitrate_caps::tokio_window_opens_once_admitted` (a `write` that `expect`s `Ok`) and `websocket::tests::axum_ws_rejects_unsupported_subprotocols` (an unexpected `ResetWithoutClosingHandshake`).
  - 20 fail at a panic their tests exercise on purpose (names such as `a_panicking_member_stops_its_siblings` and `a_panic_is_contained_and_counted`): 9 in kio, moq-json, and moq-net, 4 in moq-relay, and 7 in moq-tokio. They were not audited one by one.
  - `test-run` passes at the same instruction count as `nightly-skip` despite the 31 failures, so no unwind lane is costed here (`moq` subsequently rejected `-Z panic-abort-tests` in [moq-dev/moq#11316](https://github.com/moq-dev/moq/issues/11316#issuecomment-7629246162) and the `vango-unwind-lane` quest was dropped).

## Blaze before its rename

[Blaze](https://github.com/indexable-inc/blaze) was named ra-jit until its 2026-10-24 rename. Until 2026-11-29 the benchmark measured its pre-rename commit `d4f6027` (compiled from source, pinned in `flake.nix`) as two variants on the moq corpus: `ra-jit`, which builds with `cargo ra-jit`, and its base `ra-jit-baseline`, plain cargo on the one rustc it works with (1.99.0).
Both skipped `check` (which `cargo ra-jit` fails on moq) and ran moq only, since it needs a program to load. Rerunning them takes rust2 at [`56d96a4`](https://github.com/kixel-ai/rust2/commit/56d96a4d), the last `main` commit with them; current Blaze needs a new variant, and builds no moq-relay yet.
Blaze keeps the workspace loaded in a daemon on rust-analyzer, and after an edit compiles only the changed functions with Cranelift and splices them into the program cargo linked, or hands the build back to cargo.
The daemon kept working after a build returned, so each run waited for it to go idle before and after, and none of its work overlapped another run.
Its CPU time added the daemon's, its peak RSS added what the daemon held, and its instructions read `n/a`; the report also said how many runs the daemon built, and why cargo built the rest.
The leaf and hub markers are functions nothing calls: rustc recompiles their crate and every crate that depends on it, while Blaze, when it builds the edit itself, compiles nothing, so its times there are a lower bound.
The body edits are functions the program runs, which Blaze compiles.

Bugs seen on moq at `d4f6027`, not reported upstream:

- After the hub and leaf edits, a sync body edit the daemon builds itself links a moq-relay that never runs the edit: the relay dialing its peer hangs at `connecting` ([Edit to run](#edit-to-run)).
- Async body edits in moq-net go to cargo (every `edit-async` run): "`parsed_values_given` is not compiled by ra-jit and rustc's copy is from before the edit: an instance of it does not compile", a generic of usage-argv's. The daemon then loads the workspace again: on CI such an edit took 50.6 s and 196 CPU-s, against plain cargo's 10.5 s and 14.5 CPU-s ([run](https://github.com/kixel-ai/rust2/actions/runs/42351623273)).
- At the previous pin (`f36c848`), `cargo ra-jit check` with no build loaded read every crate of the workspace, took minutes and GBs, and failed on errors rustc does not report (`unresolved macro moq_clock::test` in moq-net's integration tests).
- On a library-only build, `cargo ra-jit build` returns after `cargo clean` without building anything.

Its measured results are in the [reference report](#reference-report-on-bare-metal) and under [Edit to run](#edit-to-run).

## rustd

[rustd](https://github.com/DioxusLabs/rustd) (MIT or Apache-2.0) is a per-user daemon on a fork of rust-analyzer: cargo has rustc build the dependencies, and the daemon compiles the workspace's own crates per function with Cranelift, keeps them in a content-addressed store on disk, shares one database across Git worktrees of a repository, and after an edit splices the changed functions into the linked program.
It is pinned to Rust 1.99.0, has no borrow checker, and never hands a build back to cargo: what it cannot compile fails the build with a reason.

Measured on 2026-12-10 on this 32-CPU host while other agents loaded it (load average about 28), with the nightly release of 2026-10-21 (rustd `main` [`ebcd234`](https://github.com/DioxusLabs/rustd/commit/ebcd234a02f769e380875b8b80e18164bba1b353), Cranelift) and rustc 1.99.0 for both sides.
[rustd.sh](rustd.sh) reruns it: `setup`, then each corpus under `quest gate`, one daemon lifetime per invocation.
Wall time swung by 2 to 3 times between runs under that load, and cargo's and rustd's arms ran at different times, so CPU time is the signal and wall time only a hint.
CPU is the command's and what it waited for (cargo, rustc, the tests), plus the daemon's and its workers' over the run, which misses a worker that exits within it, so rustd's is a lower bound.
Each edit adds or rewrites one statement at the top of a body a test or the program runs.
Plain cargo is warm and incremental (`CARGO_INCREMENTAL=1`, since the checkouts sit under a home whose `~/.cargo/config.toml` turns incremental off) in a target directory of its own; that config's `[profile.dev] debug = false` applied to both arms.
Rows give a cold run, then the median of three edits, as wall seconds / CPU seconds.

| corpus | command | cargo cold | rustd cold | cargo edit | rustd edit | verdicts that match |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| kla | `test` (unit, integration, doc) | 8.1 / 10.2 | 14.6 / 58.5 | 4.8 / 7.1 | 1.9 / 2.6 | 40 of 41 |
| moq-net | `test -p moq-net --lib`, a marker no test reaches | 65.8 / 192 | 45.0 / 298 | 38.9 / 12.2 | 1.3 / 1.5 | 1348 of 1348 |
| moq-net | the same `--features async`, a `Session::closed` edit its tests run | | | 63.6 / 40.2 | 13.5 / 53.8 | 2996 of 2996 |
| rust2-ir | `test`, alone in a workspace of its own | | 54.1 / 174 | 2.7 / 1.1 | 9.6 / 13.0 | 13 of 13 |
| rust2-release | `test` | 58.6 / 146 | 192 / 595 | 40.1 / 109 | 68.4 / 177 | 153 of 153 |
| moq-relay | `build -p moq-relay` | 63.6 / 159 | refused | 9 to 57 / 9 to 20 | refused | |

- **kla:** rustd ran 0.22 s on no change, and a second worktree's first build took 2.1 s and 7.2 CPU-s against 14.6 s and 58.5 CPU-s for the first worktree's: the shared database works.
  It miscompiles `tests/trace.rs`, whose `#[global_allocator]` counts the bytes a thread holds in a `thread_local!`: the count reads 0 under rustd, so `bounded_check_holds_linear_memory` fails where it passes under cargo, with no error from the build.
  rustd's own report lists a `thread_local!` in a global allocator as a bug it fixed (`threads-sendsync/tls-in-global-alloc.rs`), so this is a case it missed.
- **moq-relay:** every build fails: "`<moq_tokio::listen::Config as usage_argv::spec::CommandArgs>::build` is not compiled by rustd: unsupported: callee `parsed_values`: callee `parsed_values_given`: unsupported: unsized local assigned a place without metadata", the generic of usage-argv's that [Blaze](#blaze-before-its-rename) also failed on.
  The refusal is loud, but each build after it loads the workspace again: 58 to 138 s and 330 to 450 CPU-s per build, against 9 to 20 CPU-s for cargo's hub and body edits; each of cargo's sync and async body edits printed its marker.
  No body edit ran under rustd.
- **moq-net:** both edit rows run every test cargo does, with the same verdicts.
  rustd's rows come from its second daemon, whose store the first had filled (that one's cold run took 101 s and 593 CPU-s).
  rustd skips a test whose reachable code did not change and runs each test it does run in a process of its own: after the marker no test reaches it runs none (a lower bound), and after the async edit it runs those that reach it, which print the new marker 10 times as cargo's run does, for a third more CPU than cargo's incremental rebuild and run.
- **rust2-ir and rust2-release:** rustd costs more CPU than cargo.
  rust2-ir's edits cost 11 to 17 CPU-s against cargo's 0.7 to 1.1; every rust2-release test runs the edited `run`, and a process per test costs more than libtest's threads (cargo's unchanged run took 99 CPU-s), while the daemon spends 2 to 4 CPU-s compiling.
  Both crates now belong to the stable workspace. The replay still measures each in isolation, using the stable lockfile's versions.
- **Cost:** a cold daemon load took 52 to 424 CPU-s, the store grew to 6.6 GB over these runs (8 GiB by default, under `~/.cache/rustd`), and each daemon idles for 30 minutes after its last build.
  The daemon's log shows splices of 0.5 to 205 ms against full links of 27 ms to 2.1 s.

### Code audit

- **`crates/rustd/src/splice.rs`** (1,659 lines, plus `splice/debug.rs` 209, `macho.rs` 1,548, `pe.rs` 851, `wasm.rs` 800) depends only on `object`, `memmap2`, `anyhow`, and `rustc-hash`, none of rust-analyzer.
  It reads a linked ELF (x86-64, AArch64), Mach-O (arm64), or PE (x86-64) executable and a relocatable patch object, appends the patch's code, constants, unwind frames (the `.eh_frame_hdr` table extended), and load-time relocations in new segments, and writes a jump over the entry of each function the patch's global symbols replace, so calls, vtables, and function pointers reach the new code.
  A static whose value changed is written in place when it is no larger. DWARF line info for the patch is appended behind the program headers.
  Each splice first undoes the last, so it always applies to the executable as the linker wrote it, and anything it has no answer for (thread-local data, a relocation type outside x86-64's `64`, `PC32`, `PLT32`, and `GOTPCREL`/`GOTPCRELX` or AArch64's equivalents, a function shorter than the jump, a symbol defined twice) is an error after which the caller links in full.
  That is the model [vango's splicing](/vango/README.md#splice-body-only-edits) took, so it is a base to extend for a patch made of rustc's dirty `.rcgu.o` objects, which reach `thread_local!` data (std's panic count, tokio's context) that it refuses today and may use relocations outside its set. Such a patch defines its unchanged functions too, which the splice redirects harmlessly, and its internal-linkage symbols are appended without a jump, which only the patch's own code can call anyway.
  Two of its assumptions belong to rustd's link: `Baseline::read` takes the patch the executable was first linked with (an empty one for a plain link), and a splice refuses unless every function of that first patch is in the new one.
- **`crates/rustd/src/outline.rs`** (458 lines) tells an edit to function bodies from one the rest of the program can see, from rust-analyzer's syntax tree and HIR (`hir_def`, `ide_db`), so it comes with the fork.
  Its rule is right for rustd, which compiles generics and `#[inline]` bodies itself, but not for vango over rustc: it counts a generic or `#[inline]` body as unseen, while rustc copies both into downstream crates. Its other rules (no `const fn`, `async fn`, `-> impl Trait`, body given to a macro, item declared in a body, non-inert attribute) match vango's eligibility list.
- **`crates/hir-ty-codegen/store.rs`** (2,272 lines) is a content-addressed store that knows nothing of Rust: sealed packs named by their SHA-256, one locked open pack per daemon, lock-free reads and appends, a checksum per record, and an identity of rustd's build and toolchain hashed into every key. It is a sound design to borrow for a cache, but rustd's keys are hashes of rust-analyzer's database, so nothing in it serves rustc's output.
  `fragment.rs` (per-function machine code with relocations by name, a Salsa query) and `home.rs` (the crate an instance is compiled as, so `Vec<u8>::push` is cached once rather than once per calling crate) are written against rust-analyzer's HIR and Cranelift and do not transfer to a rustc-based frontend.

### Verdict

Borrow the splicer only.
Do not adopt rustd: it refuses moq-relay, miscompiles one of kla's tests with no error, costs more CPU than warm incremental cargo on rust2-ir, rust2-release, and moq-net's async edit (it wins only on kla and on an edit no test reaches), pins Rust 1.99.0 against moq's 1.98.1, checks no borrows, and carries a rust-analyzer fork.
Its cheap compile step and shared worktree database informed the [persistent frontend spike](#persistent-frontend-spike).
Lift `splice.rs` and `splice/debug.rs` (and `macho.rs` and `pe.rs` when vango splices there) into vango under their MIT license with attribution, dropping the first-patch assumption; write vango's edit classifier against rustc's rules rather than port `outline.rs`.

Reported upstream: the kla miscompile as [DioxusLabs/rustd#29](https://github.com/DioxusLabs/rustd/issues/29) and the moq-relay refusal as [DioxusLabs/rustd#30](https://github.com/DioxusLabs/rustd/issues/30).

## MIR VM edit to verdict

[mir-vm.py](mir-vm.py) rotates the order each round, writes the same fixed-width marker edit to the package root for each variant and checks the sorted passing test names and `tier=mir`.
It uses the codec fixture in this checkout, kla 0.4.0 from rust2 `652fdf13` (before extraction), and the [corpus](corpus.toml) hub at [moq.toml](/moq.toml)'s `build_rev` (`142b03bd`).
The timed selections are all eight codec tests, kla excluding `threads_`, and moq-net's 21 `coding::` plus four `route::view::` algebra tests. The moq-net selection excludes crypto proofs and router simulations.
The VM must also refuse each of the five threaded kla tests with a source span before running any test.

The tables retain historical measurements for the removed `--yolo` and `--yolo --prove` modes. Current VM runs, including replay and empty selections, use checked `--mir` only.

### Vango workspace runs

One warm edit per cell on desktop, pinned to a P-core with nightly 2026-11-12. Cells show **user + system CPU seconds / billions of retired user instructions** for the whole command.
The temporary manifests disable integration tests and doctests so native vango runs the same library tests as Cargo and the VM. Native vango ran with `--no-sandbox --real-time` because this host lacks unprivileged user namespaces. The script now uses the strict defaults, which need them and add sandbox setup to each run. All vango runs use local fingerprints with the daemon disabled. The harness restores the original `PATH` inside `perf stat` so perf's helper directory cannot invalidate build scripts.

| selection | incremental Cargo | native vango | --yolo | --yolo --prove | --mir |
| --- | ---: | ---: | ---: | ---: | ---: |
| codec-all | 0.112 / 0.734 | 0.592 / 4.527 | 0.156 / 1.218 | 0.257 / 2.146 | 0.180 / 1.417 |
| moq-hub | 2.089 / 13.363 | 11.518 / 99.108 | 1.441 / 11.333 | 5.171 / 34.496 | 1.911 / 15.027 |
| kla-serial | 1.012 / 12.177 | 1.924 / 21.324 | 38.966 / 650.682 | 39.220 / 652.006 | 40.069 / 656.133 |

On the moq-net hub edit, all 692 dependency actions stayed fresh in each VM run. YOLO used less CPU than incremental Cargo, and completing analysis after early execution cost more than checking first. The checked lane can reuse rustc incremental state. The early lanes disabled it.
Keep the serial kla searches native. The randomized oracles include 10,000 graphs and 5,000 networks with repeated searches, each safety search constructing 1,024 mutex-protected shards.

From the repository root with full history, the moq pin in `~/work/moq`, and hardware counters available, run the following in `nix develop`. Use `instructions:u` on a non-hybrid CPU.

```sh
quest gate cargo build --release -p vango -p vangod
export PATH="${RUST2_CARGO_SHIM:+$RUST2_CARGO_SHIM:}$RUST2_TOOLCHAIN/bin:$PATH"
quest gate cargo build --release --manifest-path nightly/Cargo.toml -p rust2-vm
quest gate python3 bench/build/mir-vm.test.py
quest gate python3 bench/build/mir-vm.py --cpu 2 --event cpu_core/instructions/u --runs 1 \
  --variant incremental --variant vango --variant mir-vm-checked \
  --case codec-all --case moq-hub --case kla-serial
```

### Byte buffer replay

Build both release drivers with the same pinned nightly as above. Set `BASE_VM` to the original executable in a separate checkout. Run these commands from the repository root, with Valgrind on PATH for `--diagnostics`.

```sh
quest gate python3 bench/build/mir-vm.py --buffers "$BASE_VM" --runs 5 --diagnostics
quest gate just driver test --lib -E 'package(rust2-vm) & test(vm::buffer)' --success-output immediate
```

The [guest](buffers.rs) checks each chunk against native `bytes` behavior. It alternates advance, split and copy, or splits and appends in a 4 KiB window. The script checks every selected result against libtest, warms each image and alternates drivers. CPU includes process startup, image validation, indexing and drop. Diagnostics separately count simulated instructions in `Program::execute` with Callgrind. Its treatment of repeated string instructions differs from hardware retirement.

On a Linux x86-64 Xeon 6973P VM with no hardware instruction counter, five pairs gave the following CPU milliseconds, median [range]. All six cases passed on native Rust and both drivers.

| workload | split_off | advancing range |
| --- | ---: | ---: |
| 4 KiB, one byte | 57 [55–61] | 53 [53–56] |
| 16 KiB, one byte | 134 [132–140] | 84 [78–86] |
| 64 KiB, one byte | 1198 [1170–1251] | 207 [181–210] |
| 64 KiB, 16 bytes | 118 [113–149] | 60 [54–70] |
| 64 KiB, 256 bytes | 56 [55–60] | 53 [51–54] |
| 64 KiB through window | 366 [359–382] | 162 [153–178] |

For 64 KiB read one byte at a time, `split_off` shifted 2,147,450,880 unread addresses (32 GiB at 16 bytes each). Compaction shifted 65,535, plus 43,690 consumed addresses copied to partial results. These counts exclude allocator relocations. The window shifted 65,520 unread addresses and peaked at 8,192 slots. The new one-byte guest used 81M, 323M and 1,290M simulated instructions for 4, 16 and 64 KiB. At 64 KiB, frame execution itself took 36% and writing places 11%. Short replays still pay the same startup and validation costs. The codec fixture does not call these operations.

### Persistent frontend spike

**Stop at checked, one-shot Vango.** Keeping rustc loaded saved a median 9 ms [7–14] per paired codec-one edit and 15 ms [4–21] on kla-one. The worker retained 105–118 MiB between these requests. On moq-net it retained 798 MiB and still spent 1.27 CPU-s reaching checked MIR. More importantly, it **passed a test that should fail** after a proc-macro edit. No daemon or second frontend ships.

#### What stayed expensive

The historical 0.21–0.25G instruction estimate came from an early frontend that stopped before full analysis. We first profiled checked workspace edits, empty selections and replay. The checked driver already sets an incremental directory and finalizes it after passing tests. On the first codec-one edit, 48 ms went to rustc through analysis, 83 ms to hashing dependencies and 109 ms to work outside the driver. The moq-net edit spent 1.40 s through analysis. That justified trying repeated compiler sessions.

These are **median CPU milliseconds** from the five paired trials below. Workspace is the whole command less the terminal driver action in Vango's trace. It includes toolchain discovery, dependency checks, build scripts, reporting and perf overhead. Hash times the reads and BLAKE3 updates for dependency artifacts. Analysis runs from compiler entry to `after_analysis`, including parsing, expansion and borrow checking. Lower includes test discovery through bytecode construction. Guest times `Program::execute`. Driver startup, image encoding, cache I/O and incremental finalization account for the remainder. The first five columns cover one-shot Vango. Each column takes its own median.

| selection | workspace | hash | analysis | lower | guest | resident analysis |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| codec-one | 93.02 | 82.58 | 42.13 | 0.63 | 0.04 | 40.14 |
| codec-all | 101.75 | 83.44 | 45.03 | 21.18 | 27.23 | 43.09 |
| kla-one | 81.80 | 77.04 | 66.87 | 19.74 | 2.26 | 62.00 |
| moq-hub | 1556.79 | 173.11 | 1314.29 | 42.47 | 17.51 | 1273.81 |
| kla-serial | 80.54 | 76.84 | 64.75 | 142.41 | 68969.85 | 60.32 |

This prototype reuses the process, while each session creates a new `TyCtxt`, loads metadata and runs expansion. On codec-one, eliminating even *all* checked analysis would save only 18% of the command. On moq-net, analysis accounted for 39%. All five paired CPU differences favored persistence (median 107 ms [67–318]), although workspace variation obscures how much came from the compiler. The instruction difference changed sign. On codec-all the CPU result was inconclusive (7 ms saved [−4 to 17]). On serial kla, guest execution consumed over 99% of checked CPU. Keep those searches native.

#### Same-edit results

Linux AArch64 Neoverse V3, 2026-12-17 UTC, pinned nightly 2026-11-12, release Vango and VM, incremental test profile. Each cell shows **CPU seconds / billions of retired user instructions**, median [min–max] over five rotating rounds. Empty and replay are single observations. Empty measures a separate edit selecting no tests. Replay repeated the same report without invoking rustc on the test crate. The replay still hashed dependencies (83 ms for codec-one and 169 ms for moq-net).

| selection | incremental Cargo | checked | resident | empty | replay |
| --- | ---: | ---: | ---: | ---: | ---: |
| codec-one | 0.307 [0.304–0.314] / 1.618 [1.618–1.618] | 0.238 [0.236–0.249] / 0.882 [0.882–0.941] | 0.228 [0.224–0.242] / 0.876 [0.876–0.935] | 0.228 / 0.879 | 0.184 / 0.627 |
| codec-all | 0.327 [0.307–0.335] / 1.624 [1.623–1.624] | 0.307 [0.301–0.339] / 1.315 [1.315–1.520] | 0.298 [0.291–0.343] / 1.310 [1.310–1.513] | 0.241 / 0.880 | 0.217 / 0.913 |
| kla-one | 0.527 [0.519–0.534] / 2.557 [2.557–2.558] | 0.278 [0.268–0.302] / 0.986 [0.985–1.078] | 0.264 [0.262–0.281] / 0.980 [0.979–1.072] | 0.239 / 0.846 | 0.171 / 0.508 |
| moq-hub | 4.190 [3.988–4.498] / 20.421 [20.410–20.654] | 3.386 [2.997–3.703] / 14.845 [14.777–17.786] | 3.156 [2.895–3.596] / 14.531 [14.424–17.820] | 3.117 / 14.427 | 1.553 / 6.672 |
| kla-serial | 1.777 [1.748–1.951] / 15.117 [15.116–15.494] | 69.362 [68.870–70.281] / 646.055 [645.846–647.236] | 69.706 [68.931–70.318] / 646.436 [646.264–647.095] | 0.282 / 0.850 | 67.214 / 643.985 |

| selection | Cargo peak MiB | checked peak MiB | worker retained MiB |
| --- | ---: | ---: | ---: |
| codec-one | 141 [140–141] | 117 [117–124] | 105 [105–105] |
| codec-all | 140 [140–140] | 139 [139–155] | 112 [112–112] |
| kla-one | 184 [183–185] | 145 [145–153] | 114 [114–118] |
| moq-hub | 884 [884–894] | 581 [581–604] | 798 [798–798] |
| kla-serial | 184 [179–185] | 210 [210–220] | 180 [176–180] |

Peak is the largest child high-water mark from Linux `wait4`. Retained is the idle worker's `VmRSS` after each request. One worker serves each selection, including warm-up. Only the terminal driver runs in it. Vango still resolves the toolchain, schedules the workspace and invokes a small local client. Both arms use the same instrumented VM binary. Each variant has its own target directory because `--no-cache` still permits local bytecode images. All timed commands and the worker ran on core 2. The harness adds the worker's process CPU clock and inherited user-instruction counter deltas around each request to the waited-for command's user + system CPU and `perf stat` count. Worker startup and dependency warm-up are outside the measurements.

**Parity.** The five selections had zero timed mismatches. Each edit reached analysis and matched Cargo's passing test names. Both VM variants refused all five threaded kla tests with spans. Warm-up adds the uncalled marker function. Each timed edit changes its fixed-width return literal in place, so [check.py](mir-frontend/check.py) also changes a reachable assertion. One worker passed, failed, rejected an unselected double borrow with E0499 before guest output, then passed. Diagnostic replay and the existing graph invalidations passed, including dependency, included file, environment, feature and filter changes.

**One false pass in a separate invalidation probe.** The worker re-execs in place for changed fixture environments. In the graph test the build-script change and revert restart the worker. The revert can replay bytecode without loading the macro, so the subsequent failure does not establish macro invalidation. Editing the macro directly after a pass instead changed its return value from 42 to 41 and its printed marker. Cargo and a fresh checked VM failed the assertion. The resident compiler printed the **old** macro marker and the guest passed. The probe verifies that exact counterexample. A production design would need to invalidate loaded macros and isolate their process state as well as validating bytecode. The prototype also retains forwarded variables if a later request omits them.

#### Alternatives and reproduction

[Vango's one-definition overlay](#compiling-one-definition) cut compiler CPU from 2.34 s to 53.4 ms on a different AArch64 relay edit by compiling less code. That downstream binary measurement doesn't demonstrate a full checked library-test verdict. The historical one-function kla overlay took 28.5 ms. A resident full session still spent 62 ms on kla-one analysis alone.

Salsa could keep IDE queries warm, but rust-analyzer has [its own MIR and types](https://github.com/rust-lang/rust-analyzer/blob/85a3e054730de1d669602680aa1d380d005ae5ff/crates/hir-ty/src/mir.rs#L1017) and its [lowering rejects `include_bytes!`](https://github.com/rust-lang/rust-analyzer/blob/85a3e054730de1d669602680aa1d380d005ae5ff/crates/hir-ty/src/mir/lower.rs#L1254). [The VM](/nightly/driver/vm/src/vm.rs) needs rustc's checked instances, normalized MIR, layouts and trait answers. Keeping rustc for full analysis and lowering would retain the cost being targeted. Replacing it would need another lowering implementation and evidence of equivalent borrow checking. The [rustd experiment](#rustd) paid 52–424 CPU-s for initial workspace loads and silently miscompiled a kla test. We stopped at this feasibility assessment because neither path justified building an `ra_ap_*` prototype.

Run from the repository root inside `nix develop` with full history, the pinned moq checkout and Linux hardware counters. The [build script](mir-frontend/build.py) instruments a temporary copy. Use this private-socket worker only with the trusted fixtures. It forwards only the compile-time variables these cases need. [run.py](mir-frontend/run.py) emits one JSON object per measurement.

```sh
quest gate python3 bench/build/mir-frontend/build.py
export PATH="${RUST2_CARGO_SHIM:+$RUST2_CARGO_SHIM:}$RUST2_TOOLCHAIN/bin:$PATH"
quest gate python3 bench/build/mir-frontend/check.py
nix shell nixpkgs#perf --command quest gate python3 bench/build/mir-frontend/run.py \
  --cpu 2 --runs 5 --case codec-one --case codec-all --case moq-hub --case kla-one --case kla-serial
```

### Original MIR VM spike

These prototype measurements predate the checked-only VM.

Spike baseline (2026-12-09, `nightly-2026-11-12`, `perf stat -e instructions:u` + `user+sys` CPU):

- On a temporary copy of `nightly/ts/fixtures/codec` with 8 added sync codec `#[test]` functions (2,816 LOC, including a 1,000-varint loop = 613k MIR steps, trimmed mean over 5 rounds after real body edits): one-shot `yolo-lazy` direct used 17.8x fewer instructions than `cargo miri test` on all 8 tests (`0.845G` vs `15.040G`) and 15.5x fewer on 1 test (`0.317G` vs `4.914G`), 17.9x fewer than `rust2-ts` + Bun (`5.676G`) on 1 test, and 2.7x fewer instructions (`0.317G` vs `0.849G`) and 3.0x less CPU (`0.083s` vs `0.247s`) than incremental `cargo test` on 1 test.
- On `kla` (`kla/src/lib.rs` + `kla/src/liveness.rs`, 4,457 LOC, 32 unit tests, heavy generics, trimmed mean over 5 rounds after real body edits): the `yolo-lazy` expand+HIR **frontend floor** (parse, expand, resolve, HIR only, with no MIR execution) measured `0.245G` instructions (`0.060s` CPU), vs full incremental `cargo test` (1 test) at `1.404G` (`0.400s` CPU; 5.7x instruction / 6.7x CPU headroom) and non-incremental `cargo test` at `10.418G` (`2.000s` CPU; 42.5x instruction / 33.3x CPU headroom). Skipping `mir_borrowck` alone saved 18.3% (`codec-fixture`) to 22.4% (`kla`) of full analysis.
- On `moq-net` (deps pre-warmed, `CARGO_INCREMENTAL=0`, `r2tier` spike pinned to 1 P-core via `taskset -c 0`): on `--no-default-features` (6,863 bodies), Tier 0 (`expand + typeck + mir_built`, no `analysis`/LLVM) took `9.757G` instructions / `2.131s` CPU (`21.1 ms` extra to serialize a `9.38 MB` `.r2ir`), stock `rustc --emit=metadata` took `14.931G` / `2.967s`, and monotonic in-process Tier 0 -> full `tcx.analysis(())` (`Compilation::Continue` on the same `TyCtxt` with stock `mir_borrowck`) took `15.788G` / `3.461s` (**-36.0%** instructions and **-32.1%** CPU vs separate Tier 0 + stock `rustc` check at `24.688G` / `5.098s`). On `--features async` (9,999 bodies), Tier 0 took `17.739G` / `3.838s`, stock `rustc --emit=metadata` took `27.404G` / `6.148s`, and monotonic Tier 0 -> full `tcx.analysis(())` took `28.868G` / `7.342s` (**-36.1%** instructions and **-26.5%** CPU vs separate `45.143G` / `9.986s`). On a 6-test poll-first state-machine and varint fixture (`poll_bench`, 101k MIR steps), cached `.r2ir` -> VM ran in `0.006s` / `0.035G` (21.2x less CPU than warm `cargo test`) and one-shot Tier 0 VM ran in `0.023s` / `0.095G` (5.5x less CPU than warm `cargo test`).
- Zero native UB in Tier 0: generational slot epochs caught dangling stack/box refs (`DanglingRef`), move-state tracking caught `UseAfterMove`, and container mutation versions caught slice invalidation (`StaleSlice`).

### Historical standalone driver runs

The earlier benchmark also selected `test::zigzag` and `visits_each_state_once` individually.
Measured 2026-12-14–15 on desktop, pinned to a P-core, nightly 2026-11-12.
The interleaved runs used the release driver at `4b6d706be`. Both tiers and replay passed the same selections again after review fixes at `8beca4a9c`.
Cells give **user + system CPU seconds / billions of retired user instructions**, medians of three edits.
The serial kla row uses one edit per variant, with Miri from a separate run on the same host.
Cargo builds the library test with incremental forced on or off, including in mbx.
The codec Cargo baseline varied across runs. An earlier three-edit trial on the same host measured 0.194 s / 1.268G incremental for codec-one, so treat the codec ratios as specific to this run.
Miri and Cargo run with one test thread. Both VM tiers reuse the captured Cargo invocation and lower the edited source.
Replay repeats YOLO with no edit and checks identical JSON. Empty selects zero tests on the edit, including process startup, frontend, input hashing and cache publication.

| selection | incremental | non-incremental | Miri | mir-vm-yolo | mir-vm-checked | replay | empty |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| codec-one | 0.656 / 4.563 | 1.770 / 13.930 | 1.215 / 8.628 | 0.077 / 0.431 | 0.103 / 0.545 | 0.045 / 0.287 | 0.079 / 0.420 |
| codec-all | 0.671 / 4.686 | 1.817 / 13.953 | 3.484 / 30.685 | 0.179 / 0.985 | 0.147 / 0.973 | 0.066 / 0.566 | 0.084 / 0.420 |
| kla-one | 0.376 / 1.749 | 1.334 / 10.637 | 1.016 / 9.468 | 0.108 / 0.658 | 0.142 / 0.775 | 0.042 / 0.292 | 0.069 / 0.426 |
| kla-serial | 1.163 / 12.388 | 2.259 / 21.509 | 7575.073 / 101044.274 | 42.747 / 643.141 | 39.952 / 647.995 | 39.099 / 642.177 | 0.074 / 0.426 |
| moq-hub | 2.430 / 14.576 | 12.725 / 95.015 | 12.571 / 129.525 | 0.964 / 5.337 | 1.474 / 8.756 | 0.083 / 0.753 | 0.839 / 4.659 |

Speedups divide each baseline by the corresponding VM median before rounding, in **CPU / instructions** order.

| selection | incremental / yolo | incremental / checked | non-incr. / yolo | non-incr. / checked | Miri / yolo | Miri / checked |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| codec-one | 8.55× / 10.58× | 6.34× / 8.37× | 23.06× / 32.29× | 17.11× / 25.56× | 15.83× / 20.00× | 11.74× / 15.83× |
| codec-all | 3.75× / 4.76× | 4.55× / 4.81× | 10.17× / 14.16× | 12.33× / 14.34× | 19.50× / 31.15× | 23.65× / 31.53× |
| kla-one | 3.49× / 2.66× | 2.66× / 2.26× | 12.39× / 16.18× | 9.42× / 13.73× | 9.44× / 14.40× | 7.17× / 12.22× |
| kla-serial | 0.027× / 0.019× | 0.029× / 0.019× | 0.053× / 0.033× | 0.057× / 0.033× | 177.21× / 157.11× | 189.61× / 155.93× |
| moq-hub | 2.52× / 2.73× | 1.65× / 1.66× | 13.19× / 17.80× | 8.63× / 10.85× | 13.03× / 24.27× | 8.53× / 14.79× |

Separate [workspace rebuild reference](#dev-dynamic-linking-and-mbxs-uncached-compilations), measured on nixos on 2026-11-27 without execution or a same-test ratio.

| scenario | non-incremental CPU-s / G instructions |
| --- | ---: |
| moq test-edit, cargo nextest run --no-run | 526 / 1021 |

**Stage 2.** The large empty-selection share motivated the [checked frontend experiment](#persistent-frontend-spike) above. Its phase timings separate dependency hashing from rustc.

**Execution cost.** For the 1,000-varint loop, subtract the empty selection in each pair, then take the median of seven warm pairs.
The previous driver took 48.25 ms / 0.543G and bytecode replay took 15.30 ms / 0.267G, a **3.15× CPU / 2.03× instruction** improvement on this host.
The [original spike](#original-mir-vm-spike) reported 613k steps at about 6M/s, implying 102 ms or about 6.7× relative to that estimate.
Only the first comparison is a paired measurement. It includes test-specific lowering on the old driver and decoding on replay.
The [maintainer decision](https://github.com/kixel-ai/rust2/pull/1866#issuecomment-7749127020) closes the bytecode work at the measured 3.15×. The original 5–10× execution target remains unproven.

The captured-argument benchmark and its baseline option are preserved in the earlier revision. The current `--varints` command measures paired replay through vango.

## Edit to run

Measured on 2026-11-29 for the edit-to-run baseline: how long after a moq-net body edit moq-relay runs the changed code.
Rows are the ra-jit job of `just bench` at rust2 `9b3f632`, run on `desktop` (Core Ultra 7 270K Plus, 24 CPUs) while agents loaded it, 5 runs each; a second run of 2 each at `e9ee969` agreed. Cargo here is the `ra-jit-baseline` variant, rustc 1.99.0.
The run is the [exercise](#scenarios), timed inside the edit's wall time.

| edit | variant | edit to run | of it, the run | results |
| --- | --- | ---: | ---: | --- |
| `edit-sync` | Cargo | 5.22 s | 31 ms | 5 `ok` |
| `edit-sync` | Blaze `d4f6027` | 30.2 s | 30 s | 5 `none` |
| `edit-async` | Cargo | 6.0 s | 31 ms | 5 `ok` |
| `edit-async` | Blaze `d4f6027` | 7.48 s | 42 ms | 5 `ok`, all built by cargo |

- Warm Cargo spends over 99% of the edit compiling and linking; moq-relay reaches the edited code 31 ms after it starts.
  100× is 52 to 60 ms, which leaves about 25 ms to compile the edit.
- The nightly [attribution](#attribution) of the same edits: the sync edit's 6.45 s critical path holds 2.13 s in moq-net and 4.11 s in the 8 crates rebuilt only because moq-net changed, 0.32 s of it the final link; the async edit's 9.42 s holds 2.83 s and 6.38 s, 1.12 s of it the link.
  Skipping every dependent, as [an early cutoff](/quest/m4/fork.md) would, saves at most 59% and 56%: 2.4×.
- Blaze `d4f6027` compiled every sync edit itself in about 0.1 s, but the relays it linked never ran the edit: the dialing relay logs `connecting` to its peer and goes no further for 30 s, a wrong result.
  Run alone, after one build, the same edit ran correctly in 74 ms, so it is the earlier hub and leaf edits the daemon patched in that break it.
  Every async edit went to cargo for the `parsed_values_given` reason under [Blaze before its rename](#blaze-before-its-rename), and then took 25% longer than plain Cargo.

On `mini` (M5 Pro, 15 CPUs, aarch64-darwin, load 15 to 18 from agents), Cargo on blaze's own compiler (`rustc 1.101.0-nightly (16d1ffac1 2026-10-26)`) built each body edit in 5.1 to 5.9 s, then took 0.92 to 0.98 s to reach the edit. Without the [Developer Tools exemption](#developer-tools-exemption), macOS took about 0.8 s to start a newly linked binary and 15 ms to start it again.

Current Blaze builds no moq-relay, so no edit of it is supported:

- Releases since 0.20261122.0 ship no x86-64 Linux build, so the benchmark's runner cannot run one; on that release, `blaze check` refuses moq-relay as "not one of its members" of a workspace that names it by glob (`rs/*`).
- 0.20261127.0 (stable) and 0.20261127.1 (canary) on `mini`: blaze reads no `Cargo.lock` in which a crate depends on its own published version, as moq-auth's tests do (`moq-auth 0.2.1` names two packages).
  With those two dev-dependencies removed, the build stops at 183 errors (stable) and 149 (canary): usage-derive, which moq's CLI and config derive with, compiles to a WebAssembly proc macro Wasmtime refuses ("too many locals"), 62 imports in moq-congestion do not resolve, kio gets two borrow errors rustc does not report (stable only), crossbeam-epoch's names fail (canary only), and 10 moq-cli examples are refused for a `path` outside the package.

### Spliced by vango

[vango-splice.sh](vango-splice.sh) times the `edit-sync` edit to moq-net with `vango build -p moq-relay`, through to the first marker the [exercise](#scenarios) sees, under this checkout's vango, which [splices](/vango/README.md#splice-body-only-edits) the edit into moq-relay, and under the vango of the merge base with `origin/main`, which rebuilds what depends on moq-net and links. Each arm builds its own clone cold first, with Cargo's dev defaults (incremental, full debuginfo) whatever the host's Cargo config says.

```bash
bench/build/vango-splice.sh     # 5 runs per arm; report in .tmp/vango-splice/report.md
```

Measured on 2026-12-13 on a shared 32-CPU host, 5 runs each, in billions of retired instructions:

| arm | instructions | CPU-s | wall s | results |
| --- | ---: | ---: | ---: | --- |
| splice | 4-16 | 5.3-7.2 | 6.5-13.3 | 5 `ok` |
| rebuild (merge base) | 36-52 | 10.2-12.6 | 8.6-17.3 | 5 `ok` |

- Every spliced run compiles moq-net alone, incrementally, and splices one object into moq-relay: 47 functions redirected and 7.4 MB appended to a 929 MB executable. In one run timed line by line, moq-net's compile ended 3.4 s in, the splice took 0.5 s, and the build ended at 3.9 s. A no-op build takes 0.6 to 0.9 s, and the run reaches the edit 30 to 40 ms after it starts, as in [Edit to run](#edit-to-run).
- The rebuild arm reruns moq-net, the 8 crates depending on it, and moq-relay's link. Wall times overlap because other agents loaded the host; instructions and CPU are the signal.
- rustc reuses an incremental compile's code only when the next one writes its outputs to the same place, given the `--remap-path-prefix` vango passes: with the splice compiling into a fresh scratch directory each time, moq-net recompiled whole on every edit, 20 to 24 CPU-s, slower than the rebuild. So vango compiles a splice where the unit's outputs are, with those moved aside meanwhile.
- Before splice reuse, a build with no new edit repeated the splice in about 4 s here. Vango now keeps the patch while its inputs and executable match.

### Compiling one definition

Run `nix develop --command quest gate bench/build/vango-overlay.sh` on Linux. It checks shared and independent unit tests against Cargo, then alternates five `edit-sync` runs per arm on the same nightly with release Vango, incremental dev builds and full debuginfo. Each arm warms its own copy of the [pinned corpus](corpus.toml). Only the overlay arm has the matching driver on its path. This measures a downstream binary build. Asking for the edited library as a build root or linking it directly into a doctest needs an updated archive and takes the whole-unit path.

The [driver fixture](vango-overlay-test.sh) matched Cargo for a recursive method, a caught panic including its source and backtrace frames, a test reaching its library through a dev-dependency, denied unused imports and dead code, an external archive consumer and a doctest. An eligible trait edit spliced after whole-unit compilation. An inline trait edit and an async edit rebuilt dependents. The [driver tests](/nightly/driver/vango/tests/) also rejected added methods and foreign inherent impls in test overlays.

After timing, the script checks the pinned async relay marker and builds a downstream example from [kla’s liveness doctest](https://github.com/kixel-ai/kla/blob/ef5c656fd5d981383dae04b554099c0f3459c422/src/liveness.rs#L110-L184). The async edit rebuilt and printed its marker. The example matched Cargo on all 45 edited calls to `Class::index`, and both test runs passed all 41 tests including seven doctests.

Medians on a shared AArch64 Linux host, 2026-12-13. All ten relay launches printed the new marker.

| moq-net compiler | compiler CPU | compiler wall | splice wall | edit to marker |
| --- | ---: | ---: | ---: | ---: |
| stock incremental | 2.34 s | 2.30 s | 2.54 s | 9.25 s |
| one definition | 53.4 ms | 54.4 ms | 2.54 s | 5.99 s |

Compiler time includes starting the process and loading metadata. The overlay redirected just `goaway::Producer::send` at line 125, down from 32 functions in the incremental object. Compiler CPU ranged from 52.4 to 53.4 ms, wall time from 53.9 to 74.3 ms. The preceding five-run series had a 56.4 ms wall median. An earlier five runs before skipping unused expansion data and caching the library identity had a 69.4 ms wall median. Host contention makes the wall difference hard to attribute.

Splice time includes recording the patched executable. The driver exposes private items for tests, and the relay executable here grew from 524 to 977 MB. The total also includes starting Vango, checking inputs and executable digests, restoring the previous patch, and launching the relay through the first marker. See [how Vango keeps a splice](/vango/README.md#splice-body-only-edits).

### Native edit to verdict

On WSL (Linux x86-64, 20 CPUs, XFS, 2026-12-15), the one-definition edit reached the relay marker in **1.64 s**, down from **2.65 s**. The splicer used to append a second copy of each growing debug section. Both arms used the same prelinked third-party library (`readelf -d`), and the linked files were 362.53 MB stock and 362.96 MB with the driver. The earlier AArch64 size difference did not reproduce between compilers here. Private exports and the shared rlib stay intact.

The command above alternates stock and overlay five times each. Before and after are separate series on a shared host. Times are median [range] in seconds, sizes are decimal MB after splicing. All 20 markers matched. The stock compile time also varied, so the total change includes host effects.

| relay build | MB | compiler CPU / wall | splice wall | edit to marker |
| --- | ---: | ---: | ---: | ---: |
| stock before | 665.56 | 3.34 / 3.35 | 1.15 [0.67–1.29] | 7.44 [6.85–9.19] |
| stock after | 369.56 | 2.59 / 2.63 | 0.42 [0.34–0.43] | 5.07 [4.68–5.77] |
| overlay before | 667.67 | 0.059 / 0.065 | 1.01 [0.79–1.48] | 2.65 [2.40–2.96] |
| overlay after | 371.03 | 0.055 / 0.063 | 0.34 [0.27–0.47] | 1.64 [1.16–1.93] |

A separate five-edit overlay profile used temporary `Instant` and `CLOCK_THREAD_CPUTIME_ID` probes around the operations below. The first edit had no previous patch, leaving four restores. Medians in ms, wall / CPU, exclude concurrent work on other threads.

| before | wall / CPU |
| --- | ---: |
| validate patched executable | 201 / 191 |
| check changed inputs | 0.29 / 0.29 |
| undo on private copy | 9.7 / 8.5 |
| hash linked executable before splice timer | 90 / 90 |
| stage copy | 8.7 / 8.7 |
| parse ELF and place patch | 66 / 61 |
| write patch and move sections | 316 / 288 |
| hash patched executable | 165 / 161 |
| serialize and write record | 1.2 / 1.2 |

Hashing scaled from 90 ms for 363 MB to 165 ms for 668 MB (about 4 GB/s). The patch added 5.25 MB of loadable data. `readelf -SW` showed the old splicer also moved about 295 MB of DWARF beyond the linked file, including 178 MB of `.debug_info` and 85 MB of `.debug_str`. Packing into the old ranges left those two sections in place and moved about 32 MB. The timed splice fell from 38% to 21% of the overlay loop. Verification, undo, dependency and baseline hashing, compilation and launch still run outside it.

The [verdict harness](vango-verdict.py) uses a separate pinned checkout. It warms each edit once, then measures five changes to `Producer::send` and five to `Session::closed` with `vango test --no-cache -p moq-net --features async goaway_send_receive_all_versions -- --nocapture`. Each run checks the new marker, the named test result and the compile path. The integration test calls both functions. Its executable includes the unit tests. Doctests require a library archive, so the sync edit compiles the whole library incrementally, compiles unit tests independently with `--test`, relinks the group and splices the library change into two executables. The async edit rebuilds the library and all four test targets and links both executables.

Library and build times come from the action trace. Build CPU sums compile and link actions, wall spans the first through last active build action. Splice sums both executable timers. Verdict covers the entire command, including doctests, with child user plus system CPU and monotonic wall time. These intervals overlap, so don't add the columns.

| edit | integration MB | library CPU / wall | build CPU / wall | splice wall | verdict CPU | verdict wall |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| sync before | 1006.12 | 2.83 / 3.88 | 10.71 / 12.58 | 1.31 [1.08–1.71] | 18.55 | 16.39 [15.66–17.49] |
| sync after | 601.30 | 2.45 / 3.46 | 9.76 / 11.52 | 0.55 [0.51–0.65] | 15.82 | 14.18 [13.99–15.95] |
| async before | 565.18 | 2.81 / 3.15 | 29.61 / 18.32 | — | 34.19 | 19.81 [16.20–24.71] |
| async after | 565.18 | 2.79 / 3.05 | 25.03 / 15.31 | — | 29.40 | 16.66 [16.26–17.61] |

All 20 measured verdicts passed with the expected marker. Sync splice time fell from 8% to 4% of the loop. Building the independent unit tests and linking the group still dominate. The verdict ranges overlap between series, and the async path never spliced. Its change illustrates host variability. These numbers give the native baseline for the async VM decision before affected-test selection.

## macOS first launch

[macos-first-launch.sh](macos-first-launch.sh) builds fresh, linker-signed (ad hoc) code each run and times its first and second launch, sampling the CPU of `syspolicyd`, XProtect, and `amfid` around each.
It asks whether a warm resident test host that `fork()`s and `dlopen`s a tiny freshly signed patch would dodge the first-launch cost that normal `exec` pays.

```bash
RUNS=10 REAL_BIN=~/work/moq/target/debug/moq-relay bench/build/macos-first-launch.sh   # report in .tmp/macos-first-launch/report.md
```

Arms, every one linked fresh per run:

- `a0`, `a150`: a static executable, empty or carrying a 150 MB random `__TEXT` section.
- `b0`, `b5`: a small executable (empty, or 5 MB) dynamically linked to a warm, already-launched 150 MB `libwarm.dylib`, by normal `exec`.
- `c0`, `c5`: a warm host linked to `libwarm.dylib` that `fork()`s a child to `dlopen` a fresh patch dylib (33 KB, or 5 MB) linked against it and call it; `c-fork` is the fork with no `dlopen`.
- `real`: a copy of a moq-relay debug build (128 MB in the baseline, run with `--help`), re-signed ad hoc under a fresh identifier.

The non-exempt baseline on `mini` (M5 Pro, 15 CPUs, macOS 27.2.1, SIP on, `DevToolsSecurity` disabled, load 19 to 28 from agents) shows medians of 10 runs with min and max wall in brackets.

| arm | first launch | second launch | own CPU | syspolicyd CPU | XProtect CPU |
| --- | ---: | ---: | ---: | ---: | ---: |
| `a0` | 86 ms [83, 103] | 1.4 ms | 1.4 ms | 20 ms | 0 |
| `a150` | 859 ms [848, 866] | 2.7 ms | 1.6 ms | 155 ms | 710 ms |
| `b0` | 85 ms [81, 88] | 1.6 ms | 1.3 ms | 10 ms | 0 |
| `b5` | 121 ms [113, 130] | 1.8 ms | 1.3 ms | 30 ms | 30 ms |
| `c-fork` | 0.9 ms | 0.9 ms | 0.3 ms | | |
| `c0` | 86 ms [81, 104] | 1.2 ms | 0.7 ms | 20 ms | 0 |
| `c5` | 120 ms [112, 136] | 1.4 ms | 0.8 ms | 20 ms | 40 ms |
| `real` | 732 ms [720, 744] | 9.4 ms | 16 ms | 130 ms | 580 ms |

Daemon CPU is the change in `ps` time over the launch, at 10 ms resolution, so it includes other agents' launches; the first-launch columns sit well above the second-launch ones regardless.

- Without the exemption, the first launch of every newly signed Mach-O spends about 80 ms waiting for a Gatekeeper assessment. The `syspolicyd` log shows the CloudKit notarization-ticket lookup for ad hoc code, then `Doing an XProtect scan b/c not exempt`.
- On top of that, XProtect scans the whole file at about 5 ms per MB, which is the rest of `a150`'s and moq-relay's cost.
- `fork()` + `dlopen` pays exactly what `exec` does: `c0` matches `b0` and `c5` matches `b5`. The assessment is per new file, not per process, so a warm host saves nothing over a small executable linked to a warm dependency dylib, and the [warm-host spike](https://github.com/kixel-ai/rust2/pull/1760) stopped here without building one.
- Moving the 150 MB into a warm dependency dylib cuts first launch from 859 ms (`a150`) to 85 ms (`b0`). Both split variants still pay the fixed delay without the exemption.

### Developer Tools exemption

On 2026-12-15, exempting `/usr/libexec/sshd-keygen-wrapper` in System Settings → Privacy & Security → Developer Tools removed both the fixed delay and the size-dependent scan over SSH on `mini`.
The relay launched in 14.1 ms over SSH, down from 732 ms in the non-exempt baseline.
The agent launched by the T3 service (`launchd → t3 → t3 → codex`) still paid both costs even with T3 Code enabled in Settings.
Gatekeeper assessments stayed enabled and `DevToolsSecurity` stayed disabled.

We ran the script above five times from each session, alternating SSH and T3 with `RUNS=2`, using the same [moq-relay](https://github.com/moq-dev/moq/commit/7491f0bfacc51bdeba5b60c56292e8bcdd5ad505) debug build (139 MB, up from 128 MB in the baseline).
The table shows median wall time in ms across ten fresh signatures per arm and launcher, with first-launch ranges in brackets. All 320 timed operations succeeded.

| arm | SSH first | SSH second | T3 first | T3 second |
| --- | ---: | ---: | ---: | ---: |
| `a0` | 2.3 [1.4, 4.1] | 2.1 | 87.4 [81.4, 94.9] | 2.0 |
| `a150` | 4.6 [2.7, 7.6] | 3.2 | 895.3 [866.5, 966.9] | 3.5 |
| `real` | 14.1 [12.2, 20.4] | 10.2 | 792.3 [781.5, 814.3] | 9.6 |

The relay used a median of 10.4 ms of its own CPU on first launch in both sessions. Median XProtect CPU fell from 640 ms under T3 to 0 ms over SSH.
`syspolicyd` logged XProtect scans for the T3 relay copies. TCC attributed agent work to the versioned `t3` service when checking `kTCCServiceDeveloperTool`.
[Verify each agent launcher](https://github.com/kixel-ai/dotfiles/issues/1189) with a fresh signature after setup and after T3 updates.
A dependency dylib could still help non-exempt launchers like this T3 service. Over exempt SSH, only about 4 ms separates a fresh relay launch from a warm one.

## vango against cargo

### Cold overhead on the shim

On 2026-12-18, quiet `desktop` Linux x86_64 CPUs 0–7 ran ten alternating pairs of `vango-shim.sh --jobs 8`, with and without `--empty-memos`. Every cold leg stored 599 actions and 382 blobs with zero hits. CPU and instruction totals include the daemon and detached work.

| Memos | Metric | Uncached median | Cold median | Paired median | Middle 50% | Range |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| warm | Wall (s) | 22.368 | 23.109 | 1.0497× | 0.9885–1.0686 | 0.8474–1.0962 |
| warm | CPU (s) | 124.036 | 129.504 | 1.0565× | 1.0520–1.0587 | 1.0283–1.0780 |
| warm | Instructions (G) | 1039.968 | 1088.237 | 1.0545× | 1.0540–1.0550 | 1.0518–1.0555 |
| empty | Wall (s) | 23.496 | 24.061 | 1.0629× | 1.0547–1.0870 | 0.8836–1.1031 |
| empty | CPU (s) | 127.787 | 135.031 | 1.0665× | 1.0587–1.0799 | 1.0072–1.0890 |
| empty | Instructions (G) | 1039.932 | 1092.665 | 1.0593× | 1.0591–1.0596 | 1.0578–1.0618 |

The warm-memo wall median is 1.0497× and the empty-memo wall median is 1.0629×. The maintainer accepted these quiet-host results and closed the cold-overhead quest.

[vango.sh](vango.sh) builds a corpus's tests with `cargo test --no-run` and then with [vango](/vango/README.md): cold on an empty daemon, a no-op rebuild, a wiped target restored from the same daemon, a wiped target restored by a second, empty daemon through the first one's hub, a `clippy-driver` run after the plain one, and a deny run of it into a wiped target. It then runs every test under `cargo test` and `vango test` and compares each test's outcome, keyed by its target, with [vango-parity.py](vango-parity.py), which fails the script when either run crashes, their exit statuses differ, either logs no tests, or any outcome differs. `moq` is the corpus pin's test packages; `rust2` is this checkout's vango crates. The daemons run outside the measured command, so their CPU time is a column of its own and not in the instruction count.

Run `nix develop .#build-experiments --command quest gate bench/build/vango-socket.test.sh target/debug` after building `vangod` to check both daemons and socket cleanup from a long checkout path.

```bash
bench/build/vango.sh            # moq and rust2; reports in .tmp/vango-bench/<corpus>/report.md
bench/build/vango.sh moq
bench/build/vango.sh rind
MOQ_PRO_DIR=~/work/moq.pro bench/build/vango.sh moq-pro
bench/build/vango.sh links      # unified test binaries against per-target links, below
```

The two opt-in corpora share their sources and package selection with [vango-opt.sh](vango-opt.sh). Both tools use `--profile test-fast` for rind at `70c73267`. The `moq-pro` run requires a local checkout and copies tracked files with local edits into scratch. It checks out the public moq submodule at the commit recorded by that checkout and tests `rs/api`. Setting `MOQ_PRO_DIR` alone selects nothing. Keep the scratch tree and detailed logs local.

Measured before [metadata pipelining](https://github.com/kixel-ai/rust2/pull/1728) on 2026-12-12 on this 32-CPU host at load 5 to 10, in billions of retired instructions, one run each:

| run | moq instructions | moq CPU-s | moq daemon CPU-s | moq wall s | rust2 instructions | rust2 wall s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| cargo cold | 1940 | 350 | | 36.8 | 599 | 10.1 |
| cargo with clippy, after it | 1090 | 156 | | 24.5 | 117 | 2.5 |
| vango cold | 1947 | 340 | 2.6 | 41.2 | 600 | 12.2 |
| vango no-op | 7 | 1.4 | 0 | 0.6 | 2 | 0.2 |
| vango warm, own daemon | 7 | 2.6 | 0.2 | 1.5 | 2 | 0.6 |
| vango warm, peer over hub | 7 | 2.3 | 6.9 | 7.2 | 2 | 1.5 |
| vango with clippy, after it | 1096 | 155 | 0.9 | 29.0 | 118 | 3.4 |
| vango clippy deny, wiped target | 8 | 2.4 | 0.2 | 1.3 | 2 | 0.6 |

- Every one of moq's 6479 tests and rust2's 129 has the same outcome under both tools, none failing.
- Before pipelining, vango spent about the same instructions as cargo on a cold build but took 12% (moq) to 21% (rust2) longer in that run. Its win is every later build: a host or worktree that shares the daemon, or reaches one through a hub, restores all 548 of moq's actions for 7G instructions, 0.4% of a cold build.
- A peer's restore costs 6.9 daemon CPU-s on moq, against 0.2 from its own store, for fetching, verifying, and storing each blob; its 7.2 s wall time over loopback is mostly that.
- A clippy run reruns only the workspace members, as cargo does, and a CI deny run on a wiped target restores the lint results an agent's warn run left, replaying the warnings, instead of linting again.

After [metadata pipelining](https://github.com/kixel-ai/rust2/pull/1728), merged with [cold overhead's](https://github.com/kixel-ai/rust2/pull/1704) main at `2ab5babf`, one run of `bench/build/vango.sh` on a shared 64-CPU host on 2026-12-13 measured these cold test builds against one `bench/build/vango.sh moq` run of that main without pipelining. Instruction counters were unavailable.

| corpus, vango build | load (1-min) | cargo wall s | vango wall s | vango / cargo | cargo CPU-s | vango CPU-s | vango daemon CPU-s |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| moq, pipelined | 21 to 13 | 60.5 | 71.4 | 1.18 | 502.9 | 535.6 | 5.1 |
| moq, main | 40 to 9 | 74.8 | 63.0 | 0.84 | 610.2 | 483.6 | 4.8 |
| rust2, pipelined | 21 to 13 | 17.4 | 19.4 | 1.11 | 148.4 | 142.6 | 1.4 |

Pipelined vango took longer than Cargo, and longer than main's vango, but Cargo's own cold wall time moved by 24% between the two runs, more than the difference, so single runs on this host cannot tell whether pipelining helps. Every moq test agreed in both runs. In rust2, only [the tracer tests](https://github.com/kixel-ai/rust2/pull/1798) differed, failing with `ECHILD` under either tool.

### Alternating cold moq builds

On 2026-12-13 from 19:12 to 19:30 UTC, three rounds alternated main (`1268024d`) and pipelining (`62cb4f59`) on one shared 64-CPU Linux host. Each row pairs a cold moq Cargo test build with the following cold vango build. Load was sampled before Cargo, between builds and after vango. Ratios use unrounded wall times.

| Round | Vango | 1-min load, start → switch → end | Cargo s | Vango s | Vango / Cargo |
| ---: | --- | --- | ---: | ---: | ---: |
| 1 | main | 45.14 → 26.57 → 21.12 | 65.1 | 65.5 | 1.007 |
| 1 | pipelined | 21.12 → 26.09 → 19.12 | 66.6 | 62.1 | 0.932 |
| 2 | main | 19.12 → 21.49 → 20.70 | 62.1 | 66.6 | 1.072 |
| 2 | pipelined | 20.70 → 18.52 → 17.92 | 59.9 | 64.7 | 1.081 |
| 3 | main | 17.92 → 38.97 → 52.41 | 70.5 | 84.7 | 1.201 |
| 3 | pipelined | 52.41 → 47.78 → 43.19 | 74.8 | 70.8 | 0.947 |

The median ratio fell from 1.072 on main to 0.947 with pipelining. The pipelined ratio was lower in rounds 1 and 3 and 0.009 higher in round 2. There was no consistent slowdown. Load climbed during main's third pair and fell during the pipelined pair, so these runs cannot establish the size of a speedup.

To repeat, build separate release binaries for each revision (use separate Cargo target directories to avoid stale binaries). Run only the cold steps from `bench/build/vango.sh moq` in the build-experiments shell. Use the same pinned checkout and package list throughout, a new empty target for each build and a fresh local daemon per pair. Run each `measure` through `quest gate` within one gated sequence. Omit Clippy, hub, warm builds and test execution. Instruction counters were unavailable.

### Cold test builds at the same optimization level

Run `nix develop .#build-experiments --command quest gate bench/build/vango.sh --cold-pairs 5 moq rust2`. This mode alternates which tool builds first, starting with vango. Each pair uses empty targets and a fresh local daemon. It sets `CARGO_PROFILE_DEV_OPT_LEVEL=0` for both tools so vango's [third-party default](#third-party-opt-level-in-vango) does not change the work being compared. Named package overrides still apply. The benchmark keeps `RUSTFLAGS` for both builds in this mode. It stops on a failed build, incomplete trace or unexpected reuse. Run the ordinary benchmark separately for test parity.

The private directory `.tmp/vango-bench/cold-pairs/<corpus>/` survives ordinary benchmark runs. It holds Cargo’s `--timings` report as `cargo-<round>.html` for each pair and the launch table as `launch-<round>.json` alongside `cold-<round>.json` from [vango explain](/vango/README.md) (`cold-trace.json` for the ordinary benchmark). Keep traces local because they include environment values and paths. The trace's `wall_ns` sums work on the longest dependency chain, stopping producers at metadata release for metadata readers. Add the chain's `wait_ns` for token waits. This still excludes gaps between actions, startup and finalization.

On a shared 64-CPU aarch64 Linux host with rustc 1.98.1, GNU ld.bfd failed to link the unified moq tests before the [archive ordering fix](https://github.com/kixel-ai/rust2/pull/1820). Both tools used rustc's bundled LLD for the measurements below. To reproduce in the build-experiments shell, set:

```bash
host=$(rustc -vV | sed -n 's/^host: //p')
export RUSTFLAGS="-C link-arg=-B$(rustc --print sysroot)/lib/rustlib/$host/bin/gcc-ld -C link-arg=-fuse-ld=lld"
```

Five alternating cold pairs per corpus on 2026-12-13, with no build failures or cache hits in those pairs. Values are medians, with ranges in parentheses. Compute each ratio from the raw wall times in the same round and round only the median and range for display. The profiling run timed the commands directly and used temporary wall timers around cache fetch and seed lookup, child processes (including build scripts and linkers), and final upload drain. Chain totals count children only up to metadata release where applicable. The saved trace alone gives token waits and child CPU, not the other wall timers.

| Corpus | Actions | Cargo s | Vango s | Vango / Cargo | Chain child s | Chain daemon ms | Chain token ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| moq | 558 | 40.83 (39.85–55.30) | 49.72 (41.59–53.16) | 1.044 (0.936–1.302) | 46.54 | 30 | 125 |
| rust2 | 238 | 13.90 (13.00–19.13) | 17.42 (15.42–27.05) | 1.260 (1.177–1.414) | 16.58 | 36 | 0.1 |

Drain took under 3 ms in each build. The moq comparison is noisy. Compiling the moq-net test alone took 25–32 s on the chain. On rust2, vango was slower in every pair. Cargo's fingerprint timestamps show the vango binary and its `build` integration test compiling concurrently for 1.13–1.20 s in every pair. Vango always compiled that test after the binary, taking 0.90–1.22 s before the shared link. This accounts for only part of the gap. The executable digest contributes to the test's key and a compile can read the executable through `CARGO_BIN_EXE_vango`.

Two further rust2 pairs through `--cold-pairs` without temporary timers measured 15.3 and 15.1 s for vango against 13.8 s for Cargo both times. The builds retired 776G and 773G user instructions respectively, excluding the daemon. The smaller wall gap with similar work reinforces the need to distinguish serial dependencies from variable host contention.

#### Test link inspection

After compilation, vango collects inspected objects in graph order and identifies the archives linked by only some eligible tests. Each phase can read independent inputs concurrently up to the job count. A crate linked by some but not all members of a subgroup was also partial in the full set, so collision checks need no further archive reads.

On the same ARM host, a cold run spent 36 ms on rust2 and 197 ms on moq loading test objects. Reading partial archives took another 50 and 168 ms. Starting object inspection during compilation could save at most the first interval. Instead the two phases each use parallel reads after compilation, without keeping speculative results across splice retries.

Five alternating comparisons per corpus reused the same compiled artifacts at dev opt-level 0. Temporary timers measured entry to `link::tests` through creation of its link jobs, including grouping and collision checks. Every run reported all actions fresh and produced a byte-identical launch manifest. Times are median milliseconds (range).

| Corpus | Specs | Partial archives | Links | Serial | Parallel |
| --- | ---: | ---: | ---: | ---: | ---: |
| rust2 | 12 | 149 | 4 | 111 (108–112) | 62 (55–70) |
| moq | 28 | 303 | 10 | 673 (618–749) | 447 (401–502) |

The savings amount to roughly 0.3% and 0.5% of the respective cold builds. To measure the same interval without timers, subtract the last non-link action's `end_ns` from the first link's `start_ns` in each cold trace. This also includes scheduler teardown and starting the first link thread.

```bash
jq '([.actions[] | select(.kind == "link").start_ns] | min) as $start |
    ($start - ([.actions[] | select(.kind != "link").end_ns] | max)) / 1e6' \
    .tmp/vango-bench/cold-pairs/{rust2,moq}/cold-*.json
```

Five alternating cold pairs with parallel inspection, matched LLD and no timers on 2026-12-14 UTC had zero build failures, incomplete traces or cache hits. Each row gives medians and ranges. The phase improvement is too small to establish an end-to-end speedup or parity. On rust2, the integration test still took 1.00–1.22 s after the binary finished.

| Corpus | Actions | Compile-to-link gap ms | Cargo s | Vango s | Vango / Cargo |
| --- | ---: | ---: | ---: | ---: | ---: |
| rust2 | 238 | 65 (58–217) | 14.41 (14.30–20.36) | 17.25 (15.59–20.02) | 1.091 (0.983–1.276) |
| moq | 558 | 534 (401–550) | 42.36 (41.12–45.96) | 47.32 (43.32–49.68) | 1.093 (1.053–1.152) |

#### Launch object digests

Vango used to read the original objects again in one thread after all links finished. It now hashes the bytes each inspection worker already has, in recorded linker argument order. This includes allocator shims and the original object defining `main`, even when the unified executable uses a different copy.

On the same ARM host, five alternating comparisons per corpus at dev opt-level 0 reused a fixed target after priming its links. All 238 rust2 and 558 moq actions were fresh on every measured run. All launch manifests matched byte for byte. Times are median milliseconds (range).

| Corpus | After links, before | After links, now | Full phase, before | Full phase, now |
| --- | ---: | ---: | ---: | ---: |
| rust2 | 64.9 (64.1–66.9) | 0.5 (0.4–0.6) | 194 (191–202) | 148 (146–157) |
| moq | 400.6 (398.7–412.4) | 1.3 (1.3–2.0) | 1156 (1138–1217) | 857 (812–956) |

To reproduce, build release binaries before and after this change. In `link::tests`, time from the call to `inspect(&specs, ...)` through sorting the launches, and separately from joining all link workers to the same end. Alternate the binaries on the same `test --no-run` command and daemon. Check that every action is fresh and compare `vango-tests.json` with the primed copy after each run. The full phase includes the extra hashing during inspection. Its savings are about 0.3% and 0.6% of the preceding cold medians, too small to distinguish in whole builds on this host.

#### Matched compiler and build-script timings

Five alternating cold pairs per corpus on 2026-12-14 UTC used the same ARM host, profiles and bundled LLD, with launch digests computed during inspection. No build failed and every Vango trace was complete and cold. Wall times are seconds, with median and range. The last column spans the first link start through the last link finish.

| Corpus | Actions | Cargo | Vango | Vango / Cargo | Vango links |
| --- | ---: | ---: | ---: | ---: | ---: |
| rust2 | 238 | 13.89 (13.38–14.29) | 15.85 (15.14–19.17) | 1.138 (1.121–1.341) | 0.35 (0.34–0.43) |
| moq | 558 | 43.12 (42.26–52.17) | 45.03 (42.75–46.40) | 0.993 (0.889–1.071) | 1.16 (1.11–1.34) |

For each package and target below, match Cargo's `UNIT_DATA` in the saved HTML by `name` and `target` with Vango's action `name`. Cargo reports `start` and `duration` in seconds. Vango reports `start_ns` and `end_ns` from trace creation after graph setup, including cache lookup and output processing. The clocks have different origins. Each endpoint is a separate median, and the last column subtracts durations within each pair before summarizing. Cargo includes final linking in test compilation. Vango captures those link commands for the separate phase above.

| Corpus | Unit | Cargo start–finish | Vango start–finish | Vango minus Cargo duration, s |
| --- | --- | ---: | ---: | ---: |
| rust2 | run `aws-lc-sys` build script | 1.93–4.97 | 1.87–5.23 | +0.346 (+0.310 to +2.970) |
| rust2 | `rustls` library | 5.93–7.73 | 6.20–8.04 | -0.009 (-0.125 to +0.032) |
| rust2 | run `libsqlite3-sys` build script | 1.64–5.89 | 1.59–5.85 | +0.039 (+0.008 to +0.896) |
| rust2 | `vango-cache` library | 8.28–10.07 | 8.59–10.38 | +0.010 (-0.015 to +0.037) |
| rust2 | `vango` binary | 10.08–13.84 | 10.38–14.23 | +0.005 (-0.059 to +0.093) |
| rust2 | `build` integration test | 10.08–11.30 | 14.23–15.28 | -0.175 (-0.218 to -0.086) |
| moq | run `aws-lc-sys` build script | 2.70–6.26 | 2.70–7.30 | +0.812 (+0.112 to +1.154) |
| moq | `rustls` library | 7.29–9.11 | 8.30–10.19 | -0.106 (-0.239 to +0.071) |
| moq | `object_store` library | 10.18–14.58 | 10.80–15.21 | -0.174 (-0.319 to +0.098) |
| moq | compile `workspace-hack` build script | 14.58–14.64 | 15.21–15.28 | +0.007 (-0.002 to +0.007) |
| moq | `moq-net` library | 7.11–16.94 | 6.94–16.64 | -0.339 (-1.098 to +0.282) |
| moq | `moq-net` unit tests | 14.67–43.01 | 15.31–42.66 | -2.213 (-8.376 to +1.003) |

On rust2, the `aws-lc-sys` script started within 0.18 s of Cargo in each trace but took at least 0.31 s longer. Its finish delay carried through `rustls` and `vango-cache`. The binary itself took almost the same time. Cargo overlapped the `build` integration test with it in every pair. Vango spent 0.98–1.15 s compiling that test after the binary was available, then linked. Starting it early would violate the executable dependency.

On moq, the same script also ran longer in all five pairs. Its downstream `object_store` library released the `workspace-hack` build script immediately on completion in both tools. The `moq-net` test started between 0.62 s earlier and 1.04 s later under Vango, and its duration varied by more than the whole link phase. The paired ratios straddle parity. Neither this result nor the change from the preceding batch establishes a whole-build win.

In a separate diagnostic pair on moq, the script ran from 3.14 to 9.09 s under Cargo and 2.81 to 13.08 s under Vango. Both output directories had 390 object files. Sorting their modification times, the interval between the 20th and 30th percentiles was 0.41 s for Cargo and 4.03 s for Vango. That puts much of this outlier inside native compilation. It does not identify the source of the stall.

#### Native children and fingerprint writes

On 2026-12-15 UTC on shared 64-CPU aarch64 Linux, one diagnostic cold pair per corpus used stock rustc 1.98.1 and the shell's GNU ld 2.46. A temporary Linux preload probe in the `aws-lc-sys` build script timestamped successful fork and spawn calls, matching waits, and single-byte reads and writes on the pipe identified by `CARGO_MAKEFLAGS`. Count live direct children from creation to reap, including probes and archiving. Count borrowed tokens by subtracting successful writes from successful reads. Each script also has one implicit token. The last column runs from the final token return to process exit.

| Corpus | Tool | Script process s | Children | Peak live | Tokens borrowed / returned | Peak borrowed | After return s |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| rust2 | Cargo | 4.64 | 422 | 59 | 376 / 376 | 58 | 0.56 |
| rust2 | Vango | 6.10 | 423 | 60 | 376 / 376 | 59 | 2.26 |
| moq | Cargo | 4.20 | 425 | 49 | 349 / 349 | 48 | 0.88 |
| moq | Vango | 17.84 | 425 | 60 | 379 / 379 | 59 | 6.17 |

Every spawn had a matching wait. Vango reached at least Cargo's peak concurrency. After returning its last token each script still ran 20 or 21 serial children. The `cc` crate batches object paths into archive commands of roughly 4,000 bytes. The longer serial phase accounts for most of the rust2 process difference in this sample. These probes do not measure all time waiting for pipe readiness or establish a scheduling win.

The Vango script actions took another 685 ms on rust2 and 692 ms on moq outside the child. One cost was writing the local JSON fingerprint. The moq script printed 312,051 bytes, serialized as individual numbers in a 1,203,889-byte stamp. Five alternating replays took 230 ms (221–289) writing directly and 14 ms (7–23) buffered, including reading and decoding the input. All ten files matched the original byte for byte. Buffering saves about 0.2 seconds here, a fraction of a percent of the moq build. It cannot close a multi-second gap alone.

To repeat, save the `aws-lc-sys` run's JSON from `target/vango/debug/.fingerprint/` before the benchmark removes the target. Identify it by the script's output paths. In a release build, deserialize it as `exec::Stamp`, then serialize to a fresh temporary file with `serde_json::to_writer`, directly or through `BufWriter`. Flush before persisting. Alternate the order with `hyperfine --runs 1 --shell none` and compare each result with `cmp`.

Five alternating pairs per corpus with buffering and no probe used the same GNU linker and matched dev opt-level 0. All 20 builds succeeded. All ten Vango traces were complete with no reuse. Times are seconds, median (range). The final column is the paired difference in `aws-lc-sys` run duration including fingerprinting.

| Corpus | Actions | Cargo | Vango | Vango / Cargo | Vango links | Script Δ s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| rust2 | 241 | 25.34 (21.75–33.63) | 32.98 (26.78–38.47) | 1.228 (1.144–1.395) | 2.31 (2.20–4.00) | -0.20 (-1.87 to +3.44) |
| moq | 558 | 53.57 (46.95–109.31) | 56.96 (48.76–80.39) | 1.051 (0.721–1.202) | 6.80 (5.76–8.55) | -0.54 (-8.58 to +0.72) |

The script difference changed sign on both corpora. On rust2, Vango started the `build` integration test within 4 ms of binary completion. The test took 2.15 s (1.53–2.19) before the separate links. Cargo overlapped its test with the binary for 4.12 s (3.23–6.23), including linking. On moq the `moq-net` test duration difference ranged from -25.15 to +2.67 s. The small fingerprint saving is below whole-build variation. Vango remained slower in all five rust2 pairs.

The previous LLD series is not a baseline for these GNU ld runs. With bundled LLD, `vangod` failed to link against prelinked Zstandard both with and without the probe. GNU ld leaves those crates static. The uninstrumented LLD reproduction overlapped part of the third rust2 pair on this shared host. The [hidden symbol fix](https://github.com/kixel-ai/rust2/pull/1869) cleared that failure before the x86-64 series below.

#### Serial archives and final links

On 2026-12-15 UTC, five alternating cold pairs per corpus and linker on an Intel Core Ultra 7 Linux x86-64 host used rustc 1.98.1 at dev opt-level 0. These are baselines before reusing the executable hash. For GNU ld 2.46 set `RUSTFLAGS="-C linker-features=-lld -C link-arg=-fuse-ld=bfd"`. For bundled LLD use the flags above. Keep each series in its own directory under `.tmp/vango-bench/cold-pairs/`. All builds succeeded with complete, cold Vango traces. Times are seconds, median (range). CPU excludes the daemon.

| Linker | Corpus | Cargo wall | Vango wall | Vango / Cargo | Cargo CPU | Vango CPU |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| GNU | rust2 | 12.90 (12.87–13.23) | 15.09 (14.89–15.20) | 1.168 (1.147–1.181) | 118.0 (117.0–119.8) | 111.5 (111.0–113.2) |
| GNU | moq | 40.23 (39.35–40.71) | 42.64 (42.10–43.19) | 1.059 (1.034–1.086) | 369.6 (362.8–373.5) | 347.3 (344.8–352.5) |
| LLD | rust2 | 11.71 (11.65–11.89) | 13.26 (13.13–13.36) | 1.129 (1.115–1.147) | 108.0 (107.8–108.6) | 105.9 (105.3–106.1) |
| LLD | moq | 37.97 (37.13–38.05) | 38.46 (37.68–38.71) | 1.015 (0.990–1.042) | 327.8 (321.7–329.6) | 317.7 (314.6–320.3) |

A temporary `cc` wrapper timed the real driver from fork to wait with a monotonic clock and summed user and system CPU from `wait4`. Match by `-o`, checking the final `-fuse-ld` and excluding `-c`, build scripts and prelink probes. Cargo links each test individually. Vango's longest unified links include seven test targets on rust2 and the moq-crypto group on moq. The inputs differ, so compare their contributions to the critical path. Link phase spans the first through last Vango link action.

| Linker | Corpus | Cargo test driver wall / CPU | Vango longest unified driver wall / CPU | Vango link phase |
| --- | --- | ---: | ---: | ---: |
| GNU | rust2 | build 0.956 / 0.956 | 1.334 / 1.334 | 1.402 (1.358–1.423) |
| GNU | moq | moq_net 1.688 / 1.667 | 4.865 / 4.823 | 5.037 (5.024–5.174) |
| LLD | rust2 | build 0.186 / 0.288 | 0.276 / 0.276 | 0.333 (0.331–0.350) |
| LLD | moq | moq_net 0.255 / 0.501 | 0.950 / 0.950 | 1.219 (1.195–1.242) |

With GNU ld the rust2 binary link took 0.945 s wall / 0.941 CPU under Cargo and 0.957 / 0.944 under Vango. Cargo's binary ran from 9.10 to 12.83 s and its build integration test from 9.09 to 11.27 s. Vango's binary ran from 9.12 to 12.60 s, then the test compiled until 13.49 s. It belongs to the longest link. On moq the moq_net test ran from 14.65 to 40.06 s including linking under Cargo and 13.89 to 36.63 s before linking under Vango. The longest GNU links spend almost all their elapsed time on CPU.

With bundled LLD on rust2, Cargo's binary ran from 8.86 to 11.67 s and its integration test from 8.86 to 10.21 s. Vango's binary ran from 8.97 to 11.86 s, then the test compiled until 12.74 s. The binary dependency still accounts for most of the gap even with the shorter final link phase.

For archives, set `AR` explicitly inside the measured command because Nix's perf prepends binutils to PATH. Time `ar cqD` and `ar sD` on aws-lc-sys's crypto archive with the same wrapper. A separate GNU pair per corpus had identical ordered lists of 393 object basenames. Cargo's longer target paths in this checkout required more batches. On rust2 its 21 calls totaled 0.389 s wall / 0.370 CPU against Vango's 18 at 0.329 / 0.322. On moq its 20 calls totaled 0.390 / 0.385 against 17 at 0.304 / 0.301. The five LLD pairs also ran 18 versus 21 and 17 versus 20 calls. Median wall / CPU seconds for Vango versus Cargo were 0.326 / 0.320 versus 0.392 / 0.370 on rust2 and 0.314 / 0.307 versus 0.392 / 0.375 on moq. These samples show no extra archive work under Vango.

New and restored links now share one executable hash between the launch table and link stamp. A fresh build still hashes the on-disk executable separately because its stamp can describe a splice baseline. On the 180,423,680-byte GNU moq executable, five alternating release-mode trials with `blake3::Hasher::update_reader(File::open(path)?)` measured 69.2 ms (69.0–71.1) for two reads and 34.7 ms (34.6–35.3) for one, with identical digests. Sharing the hash saves one pass, at most about 0.08% of this build on the critical path before overlap with cache uploads. Whole-build variation exceeds that saving.

#### Jobserver priority and test group readiness

On 2026-12-16 UTC on a shared Ryzen 9 9950X Linux host, the path to the rust2 binary ran through libc, jobserver, cc, cmake, aws-lc-sys, rustls, reqwest, vango-cache and vango-exec. When a token becomes available, Vango now chooses the waiting miss with the most steps left on any path to a root. Cache lookups still run immediately. Depth counts edges and gives every step equal weight.

Run `--cold-pairs 2 rust2 moq` with the [separate linker flags](#serial-archives-and-final-links) above. Each cell shows the Vango-first / Cargo-first pair in order. Wall times and the start of the aws-lc-sys build script are seconds. Sum `wait_ns` on the libc build script run and library compile for the wait column. Both unblock the native build. Each ratio uses the unrounded times from its own pair.

| Linker and policy | Corpus | Cargo | Vango | Vango / Cargo | libc wait (ms) | aws-lc-sys start |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| GNU before | rust2 | 17.48 / 19.15 | 20.12 / 20.42 | 1.151 / 1.066 | 376.5 / 255.1 | 3.48 / 3.18 |
| GNU before | moq | 46.17 / 40.91 | 44.75 / 44.90 | 0.969 / 1.098 | 970.3 / 527.1 | 4.52 / 4.39 |
| GNU priority | rust2 | 15.71 / 16.07 | 19.60 / 19.69 | 1.248 / 1.225 | 24.7 / 4.8 | 3.02 / 2.90 |
| GNU priority | moq | 41.20 / 39.97 | 46.54 / 44.81 | 1.130 / 1.121 | 28.9 / 11.4 | 3.96 / 4.00 |
| LLD priority | rust2 | 15.09 / 15.17 | 17.76 / 18.29 | 1.177 / 1.206 | 10.5 / 17.9 | 2.92 / 3.00 |
| LLD priority | moq | 38.89 / 37.48 | 40.88 / 40.57 | 1.051 / 1.082 | 11.7 / 25.0 | 4.04 / 3.98 |

Priority cut libc's wait in all four GNU comparisons and advanced the native script by 0.28–0.56 s. On rust2 the binary finished at 16.55 / 16.61 s, down from 17.00 / 17.37 s. Cargo's binary also moved, from 17.38 / 19.07 s to 15.68 / 16.04 s. The ratios got worse. These pairs show less queuing, without establishing a whole-build speedup. Cargo still started the integration test alongside its binary. Vango waited for the binary digest, compiled the test for another 1.18 / 1.21 s and took 1.76 / 1.75 s from the last compile through the final link.

On moq, trace back from the last compile (`moq_net` tests) through the dependency with the latest release, using `metadata_ns` for metadata edges and `end_ns` otherwise. Both GNU series went through object_store and reqwest, then through hyper-util in pair one and tokio-rustls in pair two. Advancing aws-lc-sys helps only the latter path. The last compile started at 16.14 / 15.67 s with priority, against 15.94 / 16.10 s before.

For each link action, subtract the largest `end_ns` of its direct members (`deps`) from the last compile finish. This gives an upper bound on overlap. Check `isolated` in `launch-<round>.json` and the target's own objects before treating a group as final. Five moq tests define global allocators (kio waiter_allocs, moq-congestion, moq-json integration, moq-net group_charge and moq-stats). Two use current_exe (moq-relay and moq-tokio integration). Each must link alone regardless of later inputs. The last of these seven finished compiling 4.18 / 4.61 s early with GNU ld, and its link took 3.37 / 3.31 s.

The remaining groups had 4, 8 and 9 members. The nine-member group finished compiling 7.02 / 6.88 s early and had the longest GNU link at 4.75 / 4.69 s. Membership still depends on later captured flags, constructor-bearing archives and symbol collisions. A matching member can join, split the group or change its name. Starting only the seven proven links early would leave the longest link after compilation, even before considering competition for CPU.

#### Compiler time after the native build

On 2026-12-17 UTC on shared Fedora x86-64 (Ryzen 9 9950X, stock rustc 1.98.1), five alternating [cold pairs](#cold-test-builds-at-the-same-optimization-level) per corpus and linker used opt-level 0 and the [GNU and bundled LLD flags](#serial-archives-and-final-links). All 40 builds succeeded. All 20 Vango traces were cold and complete. Within each series, ordered dependencies, link groups and launch isolation stayed identical. Times are medians (ranges) in seconds. Compute the ratio within each pair before taking the median. The final column starts at the last compile and ends at the last link.

| Linker | Corpus | Cargo | Vango | Vango / Cargo | Vango final phase |
| --- | --- | ---: | ---: | ---: | ---: |
| LLD | rust2 | 24.79 (17.29–28.15) | 22.94 (19.93–33.23) | 1.152 (0.877–1.261) | 0.89 (0.64–1.03) |
| GNU | rust2 | 21.15 (19.60–27.32) | 27.37 (24.01–33.53) | 1.294 (0.879–1.498) | 2.10 (2.00–2.46) |
| LLD | moq | 63.71 (52.38–109.12) | 59.95 (58.97–104.95) | 1.059 (0.720–1.126) | 5.94 (4.47–6.95) |
| GNU | moq | 48.57 (44.11–52.55) | 51.11 (48.27–65.21) | 1.094 (0.994–1.241) | 6.09 (5.19–13.65) |

To compare the same interval despite different clock origins, subtract the finish of the aws-lc-sys script run from each finish in the [matched units](#matched-compiler-and-build-script-timings). Cargo uses `start + duration`, Vango uses `end_ns`. The last column pairs the differences before summarizing.

| rust2 endpoint | Linker | Cargo | Vango | Vango minus Cargo |
| --- | --- | ---: | ---: | ---: |
| vango-exec library | LLD | 7.97 (5.83–9.60) | 6.62 (5.99–10.01) | +0.16 (−2.98 to +2.04) |
| vango binary | LLD | 15.82 (9.93–15.89) | 11.31 (10.04–17.10) | +0.11 (−4.52 to +1.28) |
| vango-exec library | GNU | 6.43 (6.09–7.36) | 6.83 (6.34–9.03) | +0.74 (−1.02 to +2.37) |
| vango binary | GNU | 13.27 (12.00–14.12) | 13.75 (11.63–14.87) | +0.40 (−2.49 to +1.68) |

For the split below, temporarily time the `process::run` call in `exec::compile` with `Instant`, then from its return through preparation of the final `Built`. This second interval includes output discovery, path scanning, hashing, observations and submission, excluding asynchronous uploads. Within the first interval time the metadata callback from opening the rmeta through sending its digest. Join by graph index to trace action id. Keep the instrumented release binary unchanged across all rounds. Cargo reports a whole unit duration including its link, while Vango captures test objects for a separate link.

| rust2 unit | LLD child s | LLD after child ms | GNU child s | GNU after child ms |
| --- | ---: | ---: | ---: | ---: |
| vango-cache | 1.93 (1.66–2.82) | 12 (10–292) | 2.07 (1.79–2.77) | 13 (9–225) |
| vango-exec | 1.50 (1.41–2.12) | 11 (9–135) | 1.47 (1.35–1.88) | 11 (9–224) |
| vango binary | 4.86 (4.02–6.98) | 36 (31–104) | 5.72 (5.24–6.86) | 40 (38–52) |
| build integration test | 1.47 (1.27–1.65) | 8 (6–62) | 1.35 (1.29–2.02) | 7 (7–8) |

Releasing vango-cache metadata took 0.69 ms (0.60–0.77) with LLD and 0.74 ms (0.67–0.87) with GNU. The binary waits for the full vango-exec archive. The script-to-binary difference changed sign with both linkers. The repeatable cost comes later. Cargo started the integration test alongside the binary. Vango needed the binary digest first, then the test compile and final phase together took several seconds. Neither faster metadata publication nor eliminating the binary's output processing would recover those seconds.

On moq, follow the latest metadata edge into reqwest through hyper-rustls. In all ten Vango runs tokio-rustls released after hyper-util, by 0.03–5.40 s with LLD and 0.14–2.09 s with GNU. Cargo's frontend sections put hyper-util later in two GNU runs, by 0.03 and 0.06 s. From the native script finish to reqwest completion, paired differences were −0.85 s (−1.13 to +1.50) with LLD and +0.41 s (−0.34 to +2.71) with GNU. Neither series isolates a consistent native build penalty.

The last moq-net test compiler ran for 30.74 s (28.13–53.65) with LLD and 25.22 s (24.31–28.42) with GNU. Processing after the child took 2.68 s (0.19–3.14) and 0.10 s (0.06–1.16) respectively. Timing from the call to `embedded_roots` through `files_digest` in the GNU series accounted for 36 ms (32–81). The longest post-compile stall in that series came after hashing. The final link phase remains a larger repeatable cost.

A separate replay used the 18 captured moq-net test objects and link spec (151 MiB) from the first moq LLD run. Alternate 12 times between scanning the files for the four absolute roots followed by BLAKE3 `update_reader`, and feeding each new read into BLAKE3 inside the same 64 KiB scan loop, excluding the overlap. Assert identical per-file digests and root matches. Neither found a root. Two passes took 44.57 ms (41.69–52.32) and one took 45.49 ms (44.00–1049.03), including the first read. There was no repeatable win. Even the entire median two-pass replay is under 0.1% of the moq LLD build. This replay cannot explain multi-second stalls during a live build.

#### Inside the last grouped link

On the same Fedora host on 2026-12-17 UTC, run the [cold pairs](#cold-test-builds-at-the-same-optimization-level) with each [linker](#serial-archives-and-final-links) separately under `taskset -c 0-31`. We ran two pairs, then three more with replay capture, alternating within each batch. Both tools built the same sources at dev opt-level 0. All 40 builds succeeded. The 20 Vango traces were cold and complete. Ordered dependencies, group membership and isolation matched within each series. The last link always contained nine targets, led by vango on rust2 and moq_crypto on moq.

To reproduce the breakdown, take temporary monotonic timestamps in [link()](/vango/crates/vango/src/link.rs) and match the output basename to the launch table. Select the link with the latest `end_ns`. Start the phase at the last non-link `end_ns`. Gap ends at the link's `start_ns`. Setup includes key construction, lookup and token acquisition. Time the dispatcher through the C compiler's exit, sum the `rename_main` calls, then time the final `run` and its returned child CPU. Time `inputs.observe` separately from listing the inputs and recording the executable. Cross-check the intervals against the action wall and CPU totals. Values are medians (ranges), calculated independently.

| Corpus and linker | Cargo s | Vango s | Paired Vango/Cargo | Final phase ms | Driver wall ms | Driver CPU ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| rust2 GNU | 25.87 (23.44–26.98) | 32.75 (25.54–47.86) | 1.369 (1.090–1.850) | 2,997 (2,206–3,356) | 2,174 (1,819–2,939) | 2,124 (1,801–2,872) |
| rust2 LLD | 20.89 (19.44–47.81) | 27.18 (25.88–42.12) | 1.278 (0.881–1.394) | 861 (704–1,931) | 643 (506–773) | 633 (471–755) |
| moq GNU | 71.19 (54.26–80.45) | 71.85 (63.94–91.57) | 1.023 (0.798–1.324) | 7,290 (5,771–13,470) | 5,998 (5,170–9,850) | 5,643 (5,117–6,595) |
| moq LLD | 66.01 (60.98–71.83) | 69.28 (63.52–106.11) | 1.050 (0.978–1.477) | 5,157 (2,665–12,167) | 1,851 (1,486–6,319) | 1,719 (1,367–2,292) |

| Corpus and linker | Gap ms | Setup ms | Dispatcher ms | Rewrite ms | Input verification ms | Record ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| rust2 GNU | 111 (106–129) | 4 (2–568) | 46 (36–423) | 18 (3–23) | 50 (13–402) | 13 (10–38) |
| rust2 LLD | 102 (88–173) | 4 (2–162) | 36 (30–861) | 26 (13–34) | 46 (41–69) | 14 (12–15) |
| moq GNU | 713 (431–1,195) | 38 (13–557) | 97 (53–287) | 71 (28–164) | 38 (21–1,441) | 35 (32–62) |
| moq LLD | 652 (489–1,609) | 38 (13–844) | 57 (44–552) | 55 (26–148) | 1,444 (125–3,011) | 37 (34–45) |

The driver occupied a median 91% of the GNU phase on rust2 and 86% on moq. With LLD the shares were 70% and 52%. Argument preparation outside the rewrites took at most 25 ms. Reading the input list and enqueueing the cache write each took under 2 ms. Input verification, which checks file digests and change times, varied even with the same input counts (335 on rust2 and 453 on moq). These runs do not isolate the cause of that variation.

For a separate replay, retain the last group's scratch directory, driver arguments and environment before cleanup. Run the driver from the same workspace with a fresh output path. GNU ld's `-Wl,--stats` reported 1.87 s on rust2 and 6.27 s on moq. For bundled LLD, add `-Wl,--time-trace=<path>` on a single-threaded replay. Writing the output took 172 of 477 ms on rust2 and 381 of 1,243 ms on moq. Parsing inputs took 70 and 219 ms. Each replay produced the original executable's SHA-256.

Alternate five pairs of the same LLD command, replacing only `-Wl,--threads=1` with `-Wl,--threads=2` in the second arm. Time through child exit and subtract child user plus system CPU counters across each call. All 20 outputs matched the originals. Positive paired differences favor two threads.

| Corpus | One thread ms | Two threads ms | Paired wall saving ms | Paired CPU saving ms |
| --- | ---: | ---: | ---: | ---: |
| rust2 | 519 (487–1,301) | 408 (389–522) | 130 (91–778) | 0 (−12 to 251) |
| moq | 1,568 (1,204–2,320) | 1,075 (835–2,109) | 369 (−639 to 1,431) | 144 (−754 to 785) |

The paired median savings would recover about 0.5% of each median cold build if they carried over unchanged. Two threads lost two moq pairs. The isolated replays have no other groups competing for job tokens and cannot establish a whole-build win. Keep the single-thread policy.

#### Time after the scheduling barriers

The [input verification experiment](https://github.com/kixel-ai/rust2/pull/1963) repeated five Vango builds per linker on moq. For the same 453 names, verification took a median 135 ms with LLD and 75 ms with GNU, 0.15% and 0.10% of command wall time. Median off-CPU time was 43 and 21 ms. The earlier LLD median of 1.44 s did not repeat. Keep digest memoization and change-time checks.

Reanalyze the retained runs with [vango-tail.py](vango-tail.py). Pass one corpus and one linker's directories in batch order, for example `python3 -I bench/build/vango-tail.py rust2 timed-lld/rust2 extra-lld/rust2`. Use `--vango-only` for the verification directories. The JSON gives each pair in run order and each group's timestamps in ns. Summary arrays give the median, minimum and maximum. Compute differences and ratios within pairs before summarizing.

Split rust2 at the end of the vango binary and moq at the start of the moq_net library test compile. Cargo's tail runs through the largest unit start plus duration, including inline links. Vango's runs through the last link finish. Overhead is raw Hyperfine command wall minus the last action's finish timestamp. It includes any startup outside each trace's clock as well as finalization. Cargo's timestamps have 10 ms precision. For parity, Vango needs a lead at the split equal to its tail plus overhead less Cargo's tail plus overhead. A negative lead permits a later split.

[Execution](/vango/crates/vango/src/exec.rs) finishes the compile schedule before preparing test links. Check each edge at metadata release for metadata readers and at completion otherwise. For every group record latest member finish M, last non-link finish C, link start S and finish E. C−M measures waiting for unrelated compiles. S−C includes preparation and dispatch. Token wait is inside D = E−S. [Explain's](/vango/crates/vango/src/explain.rs) dependency-chain work excludes waits and gaps.

Take the largest E across groups. Zero preparation would finish at C + max(D). Immediately knowing all groups would finish at max(C, max(M + D)). Both hold durations fixed, including waits. Recompute the maximum each time because a different link can finish last. The second bound ignores competition and requires foreknowledge of later inputs, so it cannot justify changing grouping or isolation.

Medians in seconds except token waits in µs. The barrier, preparation and wait columns describe the latest-finishing link. Both savings are reductions in whole-build time. Gap is paired Vango minus Cargo wall. Priority uses the two [priority pairs](#jobserver-priority-and-test-group-readiness), Compiler and Link the five pairs each above, Verification the five Vango-only runs. Each paired batch started with Vango and alternated.

| Series | Cargo tail | Vango tail | Cargo overhead | Vango overhead | C−M | S−C | Wait µs | Zero saving | Immediate saving | Gap | Required lead |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Priority rust2 LLD | 0.000 | 1.751 | 0.044 | 0.121 | 0.000 | 0.071 | 1.06 | 0.071 | 0.071 | 2.899 | 1.828 |
| Priority rust2 GNU | 0.000 | 2.950 | 0.026 | 0.112 | 0.000 | 0.076 | 0.81 | 0.076 | 0.076 | 3.755 | 3.037 |
| Priority moq LLD | 23.445 | 24.872 | 0.074 | 0.284 | 7.219 | 0.331 | 3.41 | 0.331 | 0.836 | 2.541 | 1.636 |
| Priority moq GNU | 25.840 | 29.486 | 0.066 | 0.284 | 6.946 | 0.582 | 3.65 | 0.582 | 1.699 | 5.092 | 3.864 |
| Compiler rust2 LLD | 0.000 | 2.383 | 0.060 | 0.185 | 0.000 | 0.093 | 1.74 | 0.093 | 0.093 | 2.635 | 2.515 |
| Compiler rust2 GNU | 0.000 | 3.419 | 0.081 | 0.141 | 0.000 | 0.092 | 1.71 | 0.092 | 0.092 | 6.222 | 3.472 |
| Compiler moq LLD | 31.680 | 39.204 | 1.389 | 0.892 | 11.478 | 1.018 | 3.28 | 1.018 | 2.428 | 4.503 | 9.271 |
| Compiler moq GNU | 30.080 | 31.368 | 0.076 | 0.297 | 8.295 | 0.464 | 2.91 | 0.464 | 1.742 | 4.158 | 2.338 |
| Link rust2 LLD | 0.000 | 2.760 | 0.048 | 0.150 | 0.000 | 0.102 | 0.99 | 0.102 | 0.102 | 5.809 | 2.565 |
| Link rust2 GNU | 0.000 | 4.797 | 0.063 | 0.186 | 0.000 | 0.111 | 1.08 | 0.111 | 0.111 | 8.826 | 5.422 |
| Link moq LLD | 37.010 | 40.755 | 0.447 | 0.819 | 13.214 | 0.652 | 6.19 | 0.652 | 1.742 | 3.272 | 6.296 |
| Link moq GNU | 45.790 | 38.979 | 0.094 | 0.440 | 12.430 | 0.713 | 1.63 | 0.713 | 2.089 | 1.593 | -6.886 |
| Verification moq LLD | — | 37.561 | — | 0.346 | 12.223 | 0.505 | 1.63 | 0.505 | 0.926 | — | — |
| Verification moq GNU | — | 40.560 | — | 0.457 | 11.392 | 0.537 | 7.46 | 0.537 | 2.653 | — | — |

Cargo finished rust2 at the binary in all 24 pairs. Vango still needed the binary digest for integration-test lookup, then compilation and linking. Its last group always contained the last compile. Even foreknowledge buys only the preparation interval. In the Link series Vango needed a median 2.565 s lead with LLD and 5.422 s with GNU including overhead. It reached the binary 2.452 and 3.325 s later at the paired median. The serial tail explains only part of the gap.

On moq another link becomes limiting if the nine-member group moves earlier. In the Link series the paired tail difference ranged from +1.74 to +15.28 s with LLD and −10.79 to +17.49 s with GNU. Even zero preparation leaves median wall gaps of 2.62 and 1.10 s respectively. Every matched series has a positive median residual after zero preparation. Stop profiling preparation. Shared-host variation, including a 12.93 s Vango command residual, leaves parity unproven.

To reproduce, use a quiet Linux host with a systemd user manager, delegated cgroup v2 and `kernel.perf_event_paranoid <= 1`. Check `quest gate admit --probe` for other running commands before starting.

```bash
QUEST_GATE_STAGE=finish nix develop .#build-experiments --command quest gate bench/build/vango-tail.sh
```

This runs ten alternating pairs per corpus and linker with stock rustc, 32 jobs, dev opt-level 0, fresh targets, an empty digest memo and a fresh daemon per pair. It uses the [shim benchmark's](vango-shim.sh) cgroup CPU seconds and unscaled user plus kernel instructions in billions for each build and the daemon separately. Daemon accounting includes startup, flush and shutdown outside command wall. The script moves each corpus from the ordinary cold-pair scratch path to a private `.tmp/tails.*/<linker>/` and saves the analysis as `<corpus>.json` there. To regenerate it use `python3 -I bench/build/vango-tail.py --count moq <directory>/moq`.

### Cold builds with normal defaults

One separate pair per corpus on the same Fedora host omitted the opt-level override and explicit linker flags. Cargo and Vango respectively took 32.8 and 47.7 s on rust2 (454G and 827G user instructions) and 90.6 and 94.6 s on moq (973G and 1904G). These runs overlapped other builds. The instruction counts exclude daemons and show the extra work under Vango's default profile.

Keep these results separate from scheduling parity. Vango optimizes third-party code for warm runs. One default-profile vango run per corpus did more work. On moq it ran 853 actions, including two builds of `object_store` with identical features at different optimization levels. On rust2 it ran 243 actions and the SQLite build script took 16.3 s with `OPT_LEVEL=1`. These samples identify different work and cannot establish a speedup.

### Opt-in consumer baselines

One run per row on Fedora (Ryzen 9 9950X) on 2026-12-13. Instructions are in billions and exclude the daemons. Wall time includes waiting for them.

| run | rind instructions | rind wall s | moq-pro instructions | moq-pro wall s |
| --- | ---: | ---: | ---: | ---: |
| cargo cold | 2339 | 52.3 | 3436 | 75.7 |
| cargo clippy | 852 | 24.5 | 403 | 33.9 |
| vango cold | 2339 | 39.6 | 2883 | 84.4 |
| vango no-op | 3 | 0.3 | 390 | 11.2 |
| vango warm, own daemon | 4 | 0.6 | 6 | 2.5 |
| vango warm, peer over hub | 4 | 3.0 | 6 | 18.4 |
| vango clippy | 851 | 23.8 | 407 | 40.2 |
| vango clippy deny, wiped target | 4 | 0.8 | 6 | 1.4 |

Both tools passed all 1457 rind tests. On the local checkout both passed all 78 unit tests and 8 integration tests. The same 146 integration tests failed without PostgreSQL. Neither arm filtered tests.

The first unchanged moq-pro rebuild above reran 49 of 599 actions (390G, 11.2 s). The next build restored all 599 after a target wipe. That run recorded neither job counts nor a miss trace, so its exact trigger remains unknown.

On 2026-12-15, changing only parallelism reproduced the same 49 misses on a matching 599-action checkout. The stock command omits `-j`, so vango queries available parallelism on each invocation. On the [pre-fix revision](https://github.com/kixel-ai/rust2/commit/79bce48f24d8b56d39cd777063bcb5b3c50cd74a), repeating the command with 32 CPUs available kept all actions fresh. Restricting the next invocation to 30 CPUs with `taskset -c 0-29` changed the default job count and reran all 46 scripts, both `aws-lc-sys` compiles and the test link. All 46 scripts reported `env:NUM_JOBS`.

For a controlled comparison, pass `-j32` on the cold build and `-j31` on the first unchanged rebuild of `vango test --no-clippy --allow-warnings --no-run --package=api`. Capture `vango explain --json` in the scratch source directory before wiping the target. The [fix](https://github.com/kixel-ai/rust2/pull/1785) still passes `NUM_JOBS` to scripts but excludes it from the invocation key.

| First unchanged rebuild | Reran | Raw instructions | Counter coverage | Wall s |
| --- | ---: | ---: | ---: | ---: |
| Before the fix | 49/599 | 199G | 50% | 34.9 |
| Main with the fix | 0/599 | 2.9G | 51% | 1.3 |

These `perf --no-scale` counts cover only the time the counter ran. At full coverage they would correspond to roughly 399G before and 5.7G after.

### Tokio and Quinn

Run the three-driver matrix on Linux with hardware instruction counters. Both commands use [the same pins](consumers.toml) and verify each lockfile’s SHA-256 before fetching dependencies. Tokio 1.54.1 has no committed lockfile, so Cargo resolves it as of 2026-12-13 00:00 UTC. Quinn 0.11.12 ships its lockfile.

```sh
nix develop .#build-experiments --command quest gate bench/build/vango.sh quinn tokio
# Optional dependency optimization sweep
nix develop .#build-experiments --command quest gate bench/build/vango-opt.sh quinn tokio
```

One run per row on 2026-12-16, bare-metal Ubuntu 26.04 x86_64, Intel Core Ultra 7 270K Plus (24 cores), rustc 1.98.1. Each driver uses its default test profile with incremental compilation off. Vango optimizes registry target dependencies at level 1, Cargo at 0. Shim means Cargo with `RUSTC_WRAPPER=vango-shim`. CPU seconds come from perf’s inherited task clock, which counts detached shim children. G counts billions of user-mode instructions summed across both core types. Both exclude the daemon, whose CPU seconds are separate. Wall time includes waiting for it.

| Run | Tokio wall s | CPU-s | Daemon CPU-s | G | Quinn wall s | CPU-s | Daemon CPU-s | G |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| vango cold | 13.8 | 89.4 | 1.07 | 454 | 19.5 | 78.7 | 0.52 | 436 |
| vango no-op | 0.5 | 0.7 | 0.01 | 3 | 1.1 | 0.6 | 0.02 | 4 |
| vango wiped | 1.1 | 1.7 | 0.43 | 6 | 2 | 1.2 | 0.2 | 6 |
| vango test-run | 30.7 | 80.9 | 0.01 | 329 | 1.9 | 0.9 | 0.02 | 5 |
| vango edit | 9.1 | 46.9 | 0.53 | 243 | 3.3 | 5.3 | 0.08 | 30 |
| vango cross-root | 1.2 | 2.1 | 0.53 | 7 | 12.9 | 23.8 | 0.29 | 132 |
| cargo cold | 10.3 | 76.4 | 0 | 405 | 12.3 | 41.6 | 0 | 207 |
| cargo no-op | 0.2 | 0.2 | 0 | 2 | 0.6 | 0.1 | 0 | 1 |
| cargo wiped | 12.1 | 76.8 | 0 | 405 | 10.7 | 38.9 | 0 | 207 |
| cargo test-run | 38.8 | 73.1 | 0 | 328 | 0.9 | 0.4 | 0 | 2 |
| cargo edit | 7.1 | 51.3 | 0 | 273 | 1.6 | 5 | 0 | 27 |
| shim cold | 10.7 | 83.5 | 1.69 | 423 | 10.1 | 41.3 | 0.68 | 213 |
| shim no-op | 0.2 | 0.2 | 0 | 2 | 0.2 | 0.1 | 0 | 1 |
| shim wiped | 0.9 | 3.3 | 0.87 | 13 | 1 | 1.8 | 0.29 | 7 |
| shim test-run | 37.2 | 76.8 | 0 | 329 | 0.8 | 0.4 | 0 | 2 |
| shim edit | 8.3 | 58.4 | 1.5 | 289 | 1.5 | 5.4 | 0.1 | 29 |

Cold starts with an empty target and, where applicable, an empty daemon. No-op repeats `test --no-run`. Wiped deletes the target and keeps the daemon, so stock Cargo rebuilds. Test-run executes the whole selected package including doctests with Cargo’s `--no-fail-fast` and Vango’s `--no-clippy --allow-warnings --no-sandbox --real-time`. Quinn now runs sandboxed with only `--real-time`. Edit rebuilds after inserting the same print statement for each driver in Tokio’s `Handle::current` or Quinn’s `Endpoint::local_addr`. Cross-root restores the original sources in a second checkout with a separate, prefetched `CARGO_HOME`, an empty target and the same Vango daemon and toolchain.

[Parity](vango-parity.py) matched every target, test name and outcome for all three drivers. Tokio with `full` covered 187 integration targets, 2,331 passes and 69 ignored tests overall. Quinn with default features built ring and recorded 23 passes and four ignored tests. Reports, logs and parity diffs are in `.tmp/vango-bench/<corpus>/`.

Vango restored 299 of 300 Tokio actions and 157 of 158 Quinn actions after a target wipe. Across roots, Tokio reused 286 actions, rerunning 13 build scripts and recompiling `cpufeatures` after `OUT_DIR` changed. The Tokio body edit still ran 193 actions and cost 243 G. Running tests also cost about 330 G on every driver, even though Vango finished sooner.

Quinn’s cross-root build reused 130 actions and spent 132 G on the remaining 28. Run `vango explain --json` in the relocated checkout to inspect the misses. Six compiles saw changed ring archives, including rustls and quinn-proto, and thiserror saw a changed `OUT_DIR`. The same-root edit ran only ten actions.

### Unified test binaries

`vango.sh links` runs the build benchmark's test scenarios on moq with `vango test`, without incremental compilation as CI builds: `test-build` cold on an empty daemon and target, `test-run` running every test already built, and `test-edit` rebuilding after the hub edit (a marker appended to moq-net's crate root). It runs them once with vango's [unified test binaries](/vango/README.md) and once with each test target linked alone, which a linker wrapper under a name vango does not recognize as a C compiler driver forces with the same vango and the same single-threaded lld; each arm gets its own daemon and starts from a wiped target directory, unified first. The arms must run the same tests with the same outcomes, and the report counts each arm's test executables from `vango-tests.json`.

Measured on 2026-12-13 on a 32-CPU host at load 3 to 42, in billions of retired instructions, two runs each (instructions matched to 1G across runs; CPU and wall are the range):

| scenario | unified instructions | per-target instructions | change | unified CPU-s | per-target CPU-s | unified wall s | per-target wall s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| test-build | 1956 | 1962 | -0.3% | 525-592 | 571-610 | 65-68 | 64-74 |
| test-run | 834 | 827-828 | +0.8% | 200-242 | 205-245 | 50-70 | 50-69 |
| test-edit | 979 | 983 | -0.4% | 225-243 | 279-423 | 41-43 | 47-83 |

- Both arms run all 6479 tests with the same outcomes, none failing: 28 test targets link into 10 executables unified (5 alone for a `#[global_allocator]`, 2 for `current_exe`, and 21 sharing 3 binaries) against 28 per target.
- Unifying saves 4 to 6G instructions per build, the links' share: [PR #1662](https://github.com/kixel-ai/rust2/pull/1662) measured the same links at 4.2-4.6 CPU-s unified against 11.8-12.8 per target. lld spends that time mostly waiting on memory, so the CPU it saves is larger than its instructions suggest, but a single run's CPU and wall time moved by more than that with the host's load (one per-target `test-edit` took 423 CPU-s against 279 in the other run), so these rows do not resolve it.
- Running tests costs 6 to 7G more instructions unified, in every run; it was not traced to a cause.
- So unified links (4.2-4.6 CPU-s in that PR) are about 2% of an edited moq test build's CPU and under 1% of a cold one's. Compilation dominates both builds, which motivated the [test coalescing benchmark](#test-coalescing).

### Test coalescing

Vango [keeps per-target compilation and unified linking](https://github.com/kixel-ai/rust2/pull/1715#issuecomment-7687044869). Automatic coalescing saves little on moq. On tokio, the cold compile savings come with larger rebuilds and changes to test names and process isolation.

[test_coalescing.py](test_coalescing.py) measures the effect of compiling a package’s integration test targets as one crate. It records Cargo's own rustc command for each `tests/*.rs` target and groups a package's targets whose commands match but for the crate's identity. It skips any target whose root carries a crate-level inner attribute, or whose sources use `crate::`, `extern crate`, `#[global_allocator]`, `#[macro_export]` or `current_exe`. Each group is then compiled once per target and once as a generated root of `#[path]` modules, in rotating rounds. A linker wrapper times the link apart from rustc and sums the crate's own objects, which is what a vango unified link still repeats per target. It runs every binary and compares each test's outcome. `moq` is the corpus pin's test packages. `tokio` is the 1.54.1 release that moq's lockfile takes, a traditional one-file-per-target layout. tokio commits no lockfile, so its dependencies resolve as of a fixed publish time and are checked against a pinned digest.

```bash
nix develop --command quest gate python3 -I bench/build/test_coalescing.py moq    # or tokio; ROUNDS second, default 7
```

Measured on 2026-12-13 on a 32-CPU shared host under heavy load, rustc 1.98.1, five rounds. The table gives the median, plus the range across rounds or runs, in summed user and system CPU-s. Frontend is an `--emit=metadata` compile and backend is the rest of the compile:

| corpus | eligible | compile separate | compile coalesced | frontend saved | backend saved | link separate | link coalesced | own objects |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| moq | 2 of 15 targets, 17 tests | 0.38-0.54 | 0.31-0.37 | 0.04-0.07 | 0.03-0.07 | 0.25 | 0.12 | 0.40 → 0.36 MiB |
| tokio (`--features full`) | 179 of 187 targets, 1398 tests | 75.5 (62.6-78.7) | 52.3 (40.2-57.4) | 6.3 (30%) | 15.9 (30%) | 18.9 | 0.7 | 164 → 137 MiB |

- **moq** has one eligible pair, `kio-macros`'s `machine` and `wrapper`. Its other multi-file targets already gather their modules under one root that the modules reach through `crate::` (`moq-net`, `moq-relay`, `moq-tokio` and `moq-json` `integration`). Three install a counting `#[global_allocator]`, two call `current_exe`, and `kio-macros`'s `ui` relaunches itself through `test_env`. The pair saves about 0.1 compile CPU-s and 0.13 link CPU-s, and every test passes either way. But `--exact awaits_the_poll` ran zero tests in the combined harness because the name gained a `wrapper::` prefix.
- **tokio** saves 23.2 compile CPU-s (31%). The frontend saves 6.3 CPU-s and the backend saves 15.9 CPU-s, about 30% each. The script takes each metric’s median independently, so the phase savings need not add up to the total. The 31 targets whose `#![cfg]` leaves an empty harness under `full` compile in a median 57 ms each. Combining targets also avoids repeated work such as loading dependency metadata and instantiating the same generics.
- The 18.2 CPU-s link savings compare against Cargo linking each target separately. Vango already links compatible targets together. The group has 17% fewer object bytes, but the benchmark did not time the effect on Vango’s unified link.
- The original five rounds recorded 96 tokio failures in separate runs and 238 additional failures in the combined harness that passed alone. Those runs used the workspace root and a stale temporary directory, so the counts cannot establish the effect of sharing a process. Replaying the saved binaries once from the package directory with a fresh environment gave zero failures across 1398 separate outcomes. The combined run reported only 641 outcomes before the 600-second limit. All 163 reported failures passed alone with `--exact`. The remaining 757 outcomes are unknown. Run CPU is not comparable. The original runs showed thread exhaustion and interference between tests sharing the process-wide panic hook. Preserving isolation would require a process per original target.
- A one-file change would invalidate the group. With `CARGO_INCREMENTAL=0`, rebuilding the whole group took 40.2–57.4 CPU-s versus a median 0.25 CPU-s for one separate target. The benchmark did not time an incremental edit. The group’s frontend runs serially in one rustc (10–16 CPU-s), while separate targets can compile in parallel. The largest, `rt_common`, took 10.6 CPU-s in all.

### Prelinked third-party crates

[vango-relink.sh](vango-relink.sh) builds moq-relay cold with one vango, then rebuilds it after three body edits of `rs/moq-relay/src/main.rs`, each rerunning only the bin crate's compile and its link, and runs it once per vango to compare. With [prelinking](/vango/README.md), the edits link against `deps/libvango-3p-<hash>.so` instead of the third-party rlibs.

Run `bench/build/vango-relink.sh MOQ-CHECKOUT VANGO LABEL` in the dev shell. Each run extracts the moq checkout's committed HEAD under rust2's `.tmp/` and removes the snapshot and build outputs on exit. Uncommitted edits are ignored. [The regression test](vango-relink.test.sh) saves the caller's source during a build and checks it survives both success and failure.

Measured on 2026-12-13 at the corpus pin on a shared 32-CPU x86_64 host, main at `3a5da2f` against [PR #1730](https://github.com/kixel-ai/rust2/pull/1730), in user+system CPU seconds of the whole `vango build` (vango's own count of the rerun action in parentheses), one run each:

| step | main CPU-s | prelinked CPU-s | main wall s | prelinked wall s |
| --- | ---: | ---: | ---: | ---: |
| cold | 460.1 (456.3) | 463.9 (460.3) | 71.8 | 82.0 |
| edit 1 | 4.83 (3.9) | 4.31 (3.4) | 3.78 | 2.81 |
| edit 2 | 4.92 (4.0) | 4.10 (3.3) | 4.02 | 2.54 |
| edit 3 | 5.00 (4.1) | 3.92 (3.1) | 4.58 | 2.59 |

- 222 third-party crates pass the proof and load from a 32 MB shared library.
- Each relink takes 0.5 to 1.1 CPU-s less, 11% to 22% of the edit, and about a third less wall time. The bin crate's own compile, about 3 CPU-s, stays.
- The cold build pays about 4 CPU-s once per group key, to build the library and link the proof executable. Its wall time moved more than that with the host's load.

## Affected tests

On Fedora x86-64, use a local moq clone containing the history of
`142b03bd5c8360444750872223b03db04b106978` (the measured `moq.toml` build revision).

```sh
nix develop --command quest gate cargo build --release --locked -p vango -p vangod
nix develop .#build-experiments --command quest gate bench/build/vango-affected.sh ~/work/moq
nix develop .#build-experiments --command quest gate bench/build/vango-affected.sh ~/work/moq --history
```

Each invocation creates a disposable shared clone and leaves logs under `.tmp/`.
The history run needs space for a pristine copy of the build tree (uses reflinks
when available). The performance run measures CPU seconds
(`task-clock`) and billions of retired userspace instructions for Vango
and its children, excluding the separate daemon. Each row is one sample
with incremental compilation. Both builds share a daemon, default first.
The producer runs in the pristine clone so Cargo sees the same `.git`
directory as the consumer. The first edit rewrites the millisecond divisor
in `Goaway::with_timeout` as a product. The second also binds a reference
before cloning in `Handle::consumer`.

| Step | Default CPU s | Default G instructions | Async CPU s | Async G instructions |
| --- | ---: | ---: | ---: | ---: |
| Build without running | 537.43 | 2593.53 | 67.93 | 537.64 |
| First edit without an index | 30.51 | 261.13 | 75.62 | 511.64 |
| Repeat without an index | 39.38 | 336.34 | 86.52 | 584.08 |
| Index pristine main | 229.69 | 1273.23 | 485.80 | 1957.83 |
| First edit with an index | 22.32 | 193.71 | 58.58 | 473.50 |
| First edit with `--all-tests` | 36.07 | 330.39 | 83.37 | 584.10 |
| Repeat with `--all-tests` | 37.09 | 331.90 | 83.06 | 584.04 |
| Add the second edit | 21.94 | 194.58 | 57.31 | 475.15 |
| Repeat both edits | 30.89 | 271.81 | 66.79 | 553.72 |
| Both edits with `--all-tests` | 36.86 | 331.88 | 84.33 | 584.04 |

On the unchanged two-edit tree, local selection ran 14 of 1,348 default
unit cases and saved 16.2% CPU and 18.1% of instructions over `--all-tests`.
The integration suite lacked a guard for the timeout method and ran in full.
The default build still spent about 10 CPU-seconds compiling and splicing
in either mode.

With async, selection ran 218 of 591 integration cases and saved 20.8% CPU
and 5.2% of instructions. All 3,009 unit cases ran because compile inputs
changed. The two smaller suites lacked the edited guard. Both comparisons
include discovery, fallback targets and doctests.
The one-time index cost only pays off over multiple hits.

An earlier experiment replayed individual cases but required a second
instrumented build whenever a case lacked a usable trace. That raised
default repeat CPU by 19.1% (44.55 vs 37.41 seconds). Local selection uses
the ordinary executable while [instrumented splicing](https://github.com/kixel-ai/rust2/issues/1951)
remains open.

The history script reverses production hunks against the pinned async suite,
retains the regression tests and restores pristine artifacts between edits.
Selection uses the local daemon. Each independent full run uses `--no-cache --all-tests`.
For each edit the script prints JSON with selected and total cases per JUnit suite, reasons for
fallback, counts of failing cases on filtered and all targets, and the exact
missing or extra failures. It checks case inventories and fails on any
discrepancy or a campaign with no failure on a filtered target. The scratch
directory retains the individual JUnit reports.

The 20 original reversions reproduced 43 failures across 19 commits.
Selection caught all 43, including one in a filtered target. The remaining
19 reversions ran in full, mostly because of structural changes. Keep these
as fallback controls.

The 37 supplemental edits reverse only executable statements from real
fixes, keeping helpers, documentation and later line positions intact.
Nine revisit commits from the original series. GOAWAY uses default features,
the others use `async`. Of these edits, 25 filtered at least one target,
29 reproduced failures, and eight stayed green. Selection caught 62/62
failures, 41 on filtered targets. Three more attempted body reversions
(`37b49d8042`, `07127f8f5b`, `10dd1d7556`) no longer compiled at the pin
because an argument, field or type had changed. They are excluded.

**Filtered recall was 42/42 failing cases across 21 distinct fixes** over
both series. Count a failure here only when its own target skipped cases.
The other 63/63 failures exercised full execution. These are observations on
the pinned tests and chosen hunks, including a reproduced timeout. They do
not establish recall for other edits or thread schedules.

<details>
<summary>Case counts and fallback by production reversion</summary>

Each cell gives selected/total cases. A reason after a count explains full
fallback. The last column counts full-run failures caught on targets that
skipped at least one case, over all full-run failures. The JUnit difference
was empty in both directions on every row. The single doctest ran every time.

| Original hunks | Unit | group_charge | Integration | send | Filtered failures |
| --- | --- | --- | --- | --- | --- |
| [6700de153e](https://github.com/moq-dev/moq/commit/6700de153e) changed declaration of `retry_interval` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/1 |
| [a34b8c594a](https://github.com/moq-dev/moq/commit/a34b8c594a) changed impl `DatagramServe` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/1 |
| [e4b1aa0eeb](https://github.com/moq-dev/moq/commit/e4b1aa0eeb) changed impl `GroupState` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/2 |
| [1ae5c5f808](https://github.com/moq-dev/moq/commit/1ae5c5f808) added or removed an item | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/4 |
| [81ef766b10](https://github.com/moq-dev/moq/commit/81ef766b10) generic `Buffer<N>` | 3009/3009 | 2/2 | 591/591 | 3/3 | green |
| [6ca2ed5e35](https://github.com/moq-dev/moq/commit/6ca2ed5e35) moved the type `Output` in the impl of `FrontServe` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/1 |
| [e419224dca](https://github.com/moq-dev/moq/commit/e419224dca) changed declaration of `follow_demand` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/3 |
| [5c3a8c02a6](https://github.com/moq-dev/moq/commit/5c3a8c02a6) unsupported function `poll` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/4 |
| [2969ee47b5](https://github.com/moq-dev/moq/commit/2969ee47b5) changed impl `Cursor` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/2 |
| [8d3a0c54dc](https://github.com/moq-dev/moq/commit/8d3a0c54dc) changed the struct `Answered` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/2 |
| [2fc1cf19c9](https://github.com/moq-dev/moq/commit/2fc1cf19c9) changed impl `TrackState` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/6 |
| [35aa8663eb](https://github.com/moq-dev/moq/commit/35aa8663eb) moved potential copy of `poll_drop` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/2 |
| [2ebcea5749](https://github.com/moq-dev/moq/commit/2ebcea5749) | 42/3009 | 2/2 no hits | 591/591 no hits | 3/3 no guard | 1/1 |
| [41118d073d](https://github.com/moq-dev/moq/commit/41118d073d) generic `poll_header_varint` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/1 |
| [2f84a97be1](https://github.com/moq-dev/moq/commit/2f84a97be1) moved the type `Output` in the impl of `AnnouncePrefix` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/1 |
| [dffb2a43ba](https://github.com/moq-dev/moq/commit/dffb2a43ba) changed impl `Slot` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/3 |
| [d6e175f8e1](https://github.com/moq-dev/moq/commit/d6e175f8e1) moved potential copy of `poll_ready` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/1 |
| [2832aeb7b6](https://github.com/moq-dev/moq/commit/2832aeb7b6) moved the const `POLL_INTERVAL` in the impl of `Supervisor` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/1 |
| [5e6c452305](https://github.com/moq-dev/moq/commit/5e6c452305) moved potential copy of `poll_drop` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/1 |
| [36f82ac450](https://github.com/moq-dev/moq/commit/36f82ac450) changed declaration of `encode_start_group` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/6 |

| Body-only hunks | Unit | group_charge | Integration | send | Filtered failures |
| --- | --- | --- | --- | --- | --- |
| [248054c847](https://github.com/moq-dev/moq/commit/248054c847) | 12/1348 | 0/0 no index | 58/58 no guard | 0/0 no index | 1/1 |
| [e4b1aa0eeb](https://github.com/moq-dev/moq/commit/e4b1aa0eeb) | 478/3009 | 2/2 no hits | 326/591 | 3/3 no guard | 2/2 |
| [35aa8663eb](https://github.com/moq-dev/moq/commit/35aa8663eb) `matches!` in `sync` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/2 |
| [d6e175f8e1](https://github.com/moq-dev/moq/commit/d6e175f8e1) potentially shadowed `debug_assert!` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/1 |
| [2832aeb7b6](https://github.com/moq-dev/moq/commit/2832aeb7b6) | 64/3009 | 2/2 no guard | 533/591 | 3/3 no guard | 1/1 |
| [2f84a97be1](https://github.com/moq-dev/moq/commit/2f84a97be1) `ready!` in `poll` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/1 |
| [36f82ac450](https://github.com/moq-dev/moq/commit/36f82ac450) | 51/3009 | 2/2 no guard | 339/591 | 3/3 no guard | 6/6 |
| [2fc1cf19c9](https://github.com/moq-dev/moq/commit/2fc1cf19c9) | 123/3009 | 2/2 no guard | 217/591 | 3/3 no guard | 4/4 |
| [6ca2ed5e35](https://github.com/moq-dev/moq/commit/6ca2ed5e35) | 293/3009 | 2/2 no guard | 488/591 | 3/3 no guard | 1/1 |
| [dffb2a43ba](https://github.com/moq-dev/moq/commit/dffb2a43ba) `matches!` in `poll_outcome` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/3 |
| [04c1fcfd39](https://github.com/moq-dev/moq/commit/04c1fcfd39) | 46/3009 | 2/2 no guard | 261/591 | 3/3 no guard | 3/3 |
| [73f0082bfa](https://github.com/moq-dev/moq/commit/73f0082bfa) | 30/3009 | 2/2 no guard | 207/591 | 3/3 no guard | 2/2 |
| [d140840f86](https://github.com/moq-dev/moq/commit/d140840f86) | 14/3009 | 2/2 no guard | 230/591 | 3/3 no guard | 1/1 |
| [a1195a5800](https://github.com/moq-dev/moq/commit/a1195a5800) | 212/3009 | 2/2 no guard | 340/591 | 3/3 no guard | 3/3 |
| [359dac9163](https://github.com/moq-dev/moq/commit/359dac9163) | 157/3009 | 2/2 no guard | 311/591 | 3/3 no guard | 4/4 |
| [0f4f81f9ed](https://github.com/moq-dev/moq/commit/0f4f81f9ed) | 352/3009 | 2/2 no guard | 494/591 | 3/3 no guard | 1/1 |
| [9d5cf8d0a3](https://github.com/moq-dev/moq/commit/9d5cf8d0a3) | 1210/3009 | 2/2 | 493/591 | 3/3 no guard | green |
| [1fdd840c80](https://github.com/moq-dev/moq/commit/1fdd840c80) attribute on `session_code` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/1 |
| [166f9e87bc](https://github.com/moq-dev/moq/commit/166f9e87bc) | 43/3009 | 2/2 no guard | 273/591 | 3/3 no guard | 3/3 |
| [0513c07369](https://github.com/moq-dev/moq/commit/0513c07369) potentially shadowed `unreachable!` | 3009/3009 | 2/2 | 591/591 | 3/3 | green |
| [eb6ac57cb7](https://github.com/moq-dev/moq/commit/eb6ac57cb7) | 934/3009 | 2/2 | 489/591 | 3/3 no guard | 2/2 |
| [3f3b061a99](https://github.com/moq-dev/moq/commit/3f3b061a99) | 42/3009 | 2/2 no hits | 591/591 no hits | 3/3 no guard | green |
| [e33fe24cc3](https://github.com/moq-dev/moq/commit/e33fe24cc3) attribute on `answered` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/5 |
| [0672ad56ce](https://github.com/moq-dev/moq/commit/0672ad56ce) | 16/3009 | 2/2 no guard | 207/591 | 3/3 no guard | 2/2 |
| [1d407691a4](https://github.com/moq-dev/moq/commit/1d407691a4) generic `poll` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/2 |
| [d43ff4394b](https://github.com/moq-dev/moq/commit/d43ff4394b) | 23/3009 | 2/2 no guard | 238/591 | 3/3 no guard | 1/1 |
| [eb2c51738a](https://github.com/moq-dev/moq/commit/eb2c51738a) | 68/3009 | 2/2 no guard | 257/591 | 3/3 no guard | 1/1 |
| [fb9a4fbb00](https://github.com/moq-dev/moq/commit/fb9a4fbb00) | 68/3009 | 2/2 no guard | 257/591 | 3/3 no guard | green |
| [f0b8053d36](https://github.com/moq-dev/moq/commit/f0b8053d36) | 317/3009 | 2/2 no guard | 488/591 | 3/3 no guard | 1/1 |
| [51836997ce](https://github.com/moq-dev/moq/commit/51836997ce) `ready!` in `poll_next_with` | 3009/3009 | 2/2 | 591/591 | 3/3 | green |
| [e7a37f7859](https://github.com/moq-dev/moq/commit/e7a37f7859) | 44/3009 | 2/2 no guard | 425/591 | 3/3 no guard | 1/2 |
| [6556faf923](https://github.com/moq-dev/moq/commit/6556faf923) unsupported function `demand` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/1 |
| [4beebf33be](https://github.com/moq-dev/moq/commit/4beebf33be) | 42/3009 | 2/2 no hits | 591/591 no hits | 3/3 no guard | green |
| [0382d309f4](https://github.com/moq-dev/moq/commit/0382d309f4) | 243/3009 | 2/2 no guard | 486/591 | 3/3 no guard | green |
| [6704fa5f00](https://github.com/moq-dev/moq/commit/6704fa5f00) the body of `poll` invokes `wait!` | 3009/3009 | 2/2 | 591/591 | 3/3 | 0/4 |
| [0a0c530c1c](https://github.com/moq-dev/moq/commit/0a0c530c1c) `ready!` in `poll_session_stream` | 3009/3009 | 2/2 | 591/591 | 3/3 | green |
| [3164bce00a](https://github.com/moq-dev/moq/commit/3164bce00a) | 68/3009 | 2/2 no guard | 462/591 | 3/3 no guard | 1/1 |

</details>

### Selective dirty relinking

Run the first two commands above at the [experiment revision](https://github.com/kixel-ai/rust2/commit/8040b647c0b6cdb9121f852d5e0acb154d653664).
Each cell gives CPU seconds / billions of user instructions on Fedora x86-64.
After ordinary selection and full runs, a separate full instrumented run warms
the compile cache for both comparisons. The selective run builds only selected
test roots. The oracle links all roots and runs the same selected cases.

| Mode | Clean index | Edit | Ordinary selection | All tests | Warmup | Selective | Oracle |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| Core | 255.08 / 1272.01 | First | 26.89 / 193.35 | 38.90 / 331.43 | 157.29 / 919.81 | 149.80 / 913.95 | 155.82 / 919.67 |
| Core | reused | Second | 22.59 / 194.50 | 39.02 / 331.45 | 157.05 / 919.74 | 155.18 / 915.70 | 153.42 / 919.82 |
| Async | 573.73 / 1957.41 | First | 56.26 / 349.05 | 92.96 / 583.49 | 182.40 / 1007.93 (failed) | — | — |

The sorted `vango: reached` rows matched exactly for all 12 and 14 core cases.
Skipping other roots saved less than 1% of retired instructions on each edit.
Both paths still built and ran the selected instrumented library tests.
Including the shared index once, the two selective runs cost 560.06 CPU-s
versus 564.32 for the oracle. Ordinary selection cost 304.56 including indexing,
and both full runs together cost 77.92 without indexing. These single samples
do not establish consistent CPU savings.

Async ordinary selection reached 16 of 3009 library and 210 of 591 integration
tests. Oracle warmup rejected differing paired moq-net compile inputs, so no
async comparison or second async edit ran. Keep ordinary selection and leave
dirty verdict reuse disabled.

## Parallel test targets in vango

On 2026-12-15 on Fedora x86-64 (32 logical CPUs), sharing eight workers across targets let the long `moq-audio` and `moq-json` shards overlap. Wall time fell 45% there while CPU time stayed within 2%. The smaller rust2 run spent less time waiting for separate harnesses to start and exit.

| Warm `vango test` | Wall before | Wall after | CPU before | CPU after |
| --- | ---: | ---: | ---: | ---: |
| moq, default isolation | 8.11 s | 4.42 s | 21.41 s | 21.64 s |
| rust2, host execution | 0.29 s | 0.19 s | 0.47 s | 0.44 s |

Build `cargo build --release --locked -p vango` in the rust2 dev shell at [the baseline](https://github.com/kixel-ai/rust2/commit/83e01e8ea03d02d3baf1394b663489aee0441d0f) and with this change. In that shell unset `RUSTC_WRAPPER` and `RUSTC_WORKSPACE_WRAPPER`, give each workspace its own unchanged `CARGO_TARGET_DIR`, and run each command once to warm the build, then three times with each binary. Use the median wall and median user plus system seconds from `/usr/bin/time -f '%e %U %S'`. All timed builds had only fresh actions and `--no-cache` forced real test execution.

- In [moq](https://github.com/moq-dev/moq/commit/ba3ee366bb223ebe83987ab2d02ebce0a0187bc9), run `vango test --no-cache -j8 -p moq-json -p moq-audio`.
- In rust2, run `vango test --no-cache -j8 -p rust2-ir -p rust2-c -p rust2-cpp --no-sandbox --real-time`. Two rust2-c path tests write into the checkout, which the default sandbox mounts read-only.

## Third-party opt-level in vango

On [2026-12-13 the maintainer chose level 1](https://github.com/kixel-ai/rust2/pull/1726#issuecomment-7675026381) for registry and git target dependencies under `dev`, `test`, and profiles inheriting `dev`. The quest's “combined cost falls” criterion counts all runs sharing a lockfile because the shared cache makes nearly every later run warm.

[vango-opt.sh](vango-opt.sh) measures what `opt-level` vango should give third-party target dependencies under a dev profile. For each level it appends `[profile.dev.package."*"] opt-level = <level>` to the corpus's workspace manifest (`default` leaves the manifest alone, measuring vango's own default) and, on a fresh daemon and target directory, times three runs: `test-build`, a cold `vango test --no-run` of the corpus's tests; `test-run`, those tests run; and `test-edit`, the rebuild after an edit to a crate most of the build depends on, every dependency already built. vango's wildcard reaches only target units, so build scripts, proc macros, and their dependencies stay at `0` throughout, and named overrides (moq's `sonora` and `zlib-rs` at 3, moq.pro's 248 named crates at 1) win at every level. Everything builds without incremental compilation, as CI does.

```bash
bench/build/vango-opt.sh                                  # moq, rust2, rust2-ffi, and rind
MOQ_PRO_DIR=~/work/moq.pro bench/build/vango-opt.sh moq-pro  # a local checkout; never cloned
VANGO_OPT_LEVELS="0 default" bench/build/vango-opt.sh moq
```

Today `vango-opt.sh rust2-ffi` selects `rust2-ffi` and `rust2-ffi-tests` from the stable root workspace. The integration tests export fixtures and exercise them from each language the host supports. When we measured them below, both packages still belonged to the nightly workspace.

For the other corpora in that run, `moq` used moq.toml's build pin and test packages, `rust2` covered vango and the stable rust2-ffi crates, `rind` used `kixel-ai/rind` at `70c73267` (its core, digest, AEAD, KEM, signature, and rustls crates), and `moq-pro` used moq.pro's `rs/api` at `5990b97a`.

Measured on 2026-12-13 on `fedora` (Ryzen 9 9950X, 32 CPUs, load 6 to 20), one run each, in billions of retired instructions against stock `dev` (level 0). `default` is vango's built-in `opt-level = 1`, run on this change's tree; it measured within 1% of the explicit level 1 on every corpus, though it leaves moq-pro's `moq` submodule crates, path dependencies, at 0:

| corpus | level | test-build | test-edit | test-run | cold (build + run) | warm (edit + run) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| moq | 0 | 1939 | 968 | 861 | 2800 | 1829 |
| moq | 1 | 3744 (+93%) | 965 | 569 (-34%) | 4313 (+54%) | 1534 (-16%) |
| moq | 2 | 4055 (+109%) | 946 | 562 (-35%) | 4617 (+65%) | 1508 (-18%) |
| moq | default | 3745 | 965 | 570 | 4315 (+54%) | 1535 (-16%) |
| rust2 | 0 | 763 | 141 | 391 | 1154 | 532 |
| rust2 | 1 | 1362 (+79%) | 141 | 294 (-25%) | 1656 (+44%) | 435 (-18%) |
| rust2 | 2 | 1755 (+130%) | 139 | 299 (-24%) | 2054 (+78%) | 438 (-18%) |
| rust2 | default | 1363 | 143 | 297 | 1660 (+44%) | 440 (-17%) |
| rust2-ffi | 0 | 643 | 280 | 3752 | 4395 | 4032 |
| rust2-ffi | default | 1104 (+72%) | 279 | 3715 (-1%) | 4819 (+10%) | 3994 (-1%) |
| rind | 0 | 1125 | 272 | 2497 | 3622 | 2769 |
| rind | 1 | 2021 (+80%) | 273 | 1984 (-21%) | 4005 (+11%) | 2257 (-18%) |
| rind | 2 | 2250 (+100%) | 268 | 2009 (-20%) | 4259 (+18%) | 2277 (-18%) |
| rind | default | 2019 | 273 | 1974 | 3993 (+10%) | 2247 (-19%) |
| moq-pro | 0 | 2585 | 374 | 198 | 2783 | 572 |
| moq-pro | 1 | 2785 (+8%) | 374 | 196 (-1%) | 2981 (+7%) | 570 (0%) |
| moq-pro | 2 | 2823 (+9%) | 373 | 184 (-7%) | 3007 (+8%) | 557 (-3%) |
| moq-pro | default | 2769 (+7%) | 373 | 196 (-1%) | 2965 (+7%) | 569 (-1%) |

- Every level passes and fails the same tests (`default` adds this change's 2 tests to rust2's): all of moq's 6406 and rind's 1364 pass; rust2 fails the same 5 (four of `rust2-pack`'s web and semver checks and a `vango-shim` trace test, which need tools or git history the copied tree lacks), rust2-ffi the same 33 (exports to languages the bench shell has no toolchain for), and moq-pro the same 181 of 297 (its integration tests need PostgreSQL), so moq-pro's `test-run` leaves out the database tests that moq.pro already names at 1 and is not its real test cost.
- Level 1 wins: it saves as much as 2 at run time on moq, rust2, and rind (within 1 point), for 229 to 393G less per cold build; only moq-pro's level 2 saves more, 12G per run, for 38G more per cold build.
- `test-edit` moves under 3% at either level, since members stay at 0 and their own code dominates the rebuild.
- A cold build costs 7 to 93% more and a warm run 0 to 19% less. Summed over the five corpora, `default` costs 3945G more per cold build (7055G to 11000G) and saves 949G per warm edit and test run (9734G to 8785G), so it pays back after about 4 test runs per lockfile (moq 6.1, rust2 6.5, rind 1.7, rust2-ffi 12, moq-pro about 60 without its database tests). vango's cache builds each dependency once per lockfile and serves it to every later run, worktree, and host through a hub, so the fleet pays the cold side once and the warm side on every CI and agent test run.
- rust2-ffi's levels 1 and 2 are left out: an explicit wildcard in `nightly/Cargo.toml` also reaches the glue crates the tests export, whose manifests copy the workspace's profiles, so cargo rebuilt every glue dependency optimized (`perf record` at level 2: the exporter's own code fell from 111G to 30G while LLVM grew by 618G). `default` changes no manifest, so the glue builds as before and only the exporter speeds up.

## Optimized library test overlays in vango

Keep the overlay limited to unoptimized libraries. On the workspace member `rust2-ir` at dev opt-level 3, the overlay saved 22% of cold library-and-test CPU. It saved no measurable CPU on `build`, grew the rlib 2.1% and added 8 bytes to one stripped consumer. One workload with overlapping runtime ranges cannot rule out slowdowns from exporting private items.

Five alternating stock/driver pairs on Linux x86-64 (Xeon 6973P-C VM), median [min, max]. Compile figures are Vango's per-process CPU totals with dependencies fresh, cache and incremental off. Runtime includes writing the consumer's output to a file. No hardware PMU was available.

| Work | Stock | Driver |
| --- | ---: | ---: |
| `build` library CPU-s | 21.3 [20.3, 21.9] | 21.4 [20.6, 22.2] |
| `test --no-run` library and tests CPU-s | 33.9 [33.4, 34.8] | 26.5 [26.1, 30.1] |
| `test --no-run` tests alone CPU-s | 12.5 [12.0, 13.1] | 4.7 [4.3, 4.9] |
| Consumer CPU-s (user + system) | 0.79 [0.74, 0.81] | 0.78 [0.75, 0.85] |
| Consumer elapsed seconds | 1.19 [0.91, 1.51] | 0.93 [0.91, 1.10] |
| rlib bytes | 5,789,934 | 5,909,302 |
| Stripped consumer bytes | 903,656 | 903,664 |

The library alone still costs about four fifths of the overlay pair. The 7.8 CPU-s saved on tests alone accounts for the 7.4 saved together within noise. Both test binaries passed all 13 tests. No compile failed or fell back, and each pair produced identical 44,244,200-byte output.

To reproduce, temporarily extend the final condition in [`dedup::eligible`](/vango/crates/vango/src/dedup.rs) to `(profile.opt_level == "0" || !profile.release)`. In [vango-dedup.sh](vango-dedup.sh)'s `vango` function only, set `CARGO_PROFILE_DEV_OPT_LEVEL=3 CARGO_INCREMENTAL=0` alongside `CARGO_TARGET_DIR` and add `-v`, saving the merged output before `cpu` filters it to check for fallback. Run `bench/build/vango-dedup.sh rust2-ir rust2_ir 5` in the dev shell with no other driver on PATH. Verify `vango units --of test` and `--of build` show level 3 for the member under the same environment and only the driver arm emits a `.vango` sidecar.

For runtime and size, link this consumer against each final `build` rlib with the pinned nightly's `rustc --edition=2024 -C opt-level=3 -C strip=symbols -L dependency="$deps" --extern rust2_ir="$rlib"`, where `deps=.tmp/vango-dedup/target-{stock,dedup}/vango/debug/deps` for the corresponding arm. Alternate five pairs from the repository root under GNU time (`%U %S %e`), redirect stdout to separate files and compare each pair with `cmp`.

```rust
fn main() {
    let docs = std::fs::read_to_string("ffi/README.md").unwrap();
    for _ in 0..200 {
        let out = rust2_ir::doc::plain(std::hint::black_box(&docs));
        print!("{out}");
    }
}
```

## Checking every vango overlay after expansion

Keep the source scan and the conditional expansion check. On `rust2-driver-launch`, forcing the check cost a median 11 ms of CPU per test rebuild (7%) and 15 ms with the library cold too (5%). Each was slower in 27 of 30 pairs. The ranges overlap, but the paired medians held in both run orders (11 ms for tests alone and 14–16 ms together).

Compile CPU-s, median [min, max], on Linux x86-64, Core Ultra 7 270K Plus. [PR #1752](https://github.com/kixel-ai/rust2/pull/1752) adapted [vango-dedup.sh](vango-dedup.sh) to alternate two debug drivers on the pinned nightly, dependencies fresh, cache off. Both kept the scanner to isolate the added check. The forced driver always collected expanded items in `library::Callbacks::after_expansion`, triggering the original test crate's expansion and comparison. Vango printed five decimal places for both arms.

| Cold units | Pairs | Current trigger | Forced |
| --- | ---: | ---: | ---: |
| launch tests | 30 | 0.150 [0.141, 0.206] | 0.161 [0.157, 0.195] |
| launch library and tests | 30 | 0.310 [0.294, 0.354] | 0.324 [0.309, 0.398] |
| launch library | 30 | 0.161 [0.152, 0.234] | 0.161 [0.149, 0.210] |
| rust2-ffi library | 5 | 3.941 [3.918, 4.200] | 4.033 [3.907, 4.106] |
| rust2-ts library | 5 | 11.355 [7.845, 13.215] | 9.382 [8.112, 15.026] |

The launch library went from no expansion hashes to 42, with no measurable library-only penalty. Both test binaries linked its rlib, `vango test -v` reported no fallback, and all 11 tests passed with each driver and stock rustc. No builds failed. The two larger libraries already wrote identical hashes in both arms (476 and 1,886 items respectively), so their spreads measure noise and tell us nothing about adding hashing to a large crate that skips it.

## Generic sharing under vango

[mono-bank.sh](mono-bank.sh) measures how much of a build goes to generic instances that more than one compile codegens, under `vango` on the pinned nightly, in three arms:

- `share`: rustc's default. An unoptimized build (opt-level 0 or 1, as `dev` and `test` are) already runs with `-Z share-generics=yes`, on stable too: a compile reuses any instance a crate it loads exported, and codegens only the rest.
- `noshare`: the same with `-Z share-generics=no`, to show what that default buys.
- `bank`: `share` plus a generated `mono-bank` crate every workspace library (or binary-only package) depends on and loads with `extern crate`. A census lists each compile's mono items ([mono-rustc.sh](mono-rustc.sh) with `-Z print-mono-items`); [mono_bank.py](mono_bank.py) writes one function per external instance a workspace compile codegens whose types all come from crates outside the workspace, reifying it as a pointer (drop glue as `drop_in_place::<T>`), drops each line rustc rejects, and then each dependency no remaining line names. The bank depends only on crates of the build with one version each, at the build's features, so it adds no crate to it. A proc macro's test pulls its dev-dependencies in with the host's features, which would compile the bank twice, so members a proc macro tests with (kio in moq) go without it. [mono_bank.test.py](mono_bank.test.py) checks the generator.

Each arm starts from an empty daemon and target: `test-build` cold without incremental compilation, as CI builds; `test-edit` after an edit to the hub; `test-restore` into a wiped target from the daemon; then, on a second empty daemon, `build` cold with incremental compilation and the `edit-leaf` and `edit-hub` rebuilds. `share-control` repeats `share` as an A/A control. `moq` is the corpus pin's test packages and `moq-relay`; `rust2` is this checkout's vango crates, with vango-cache as the hub and vangod as the leaf.

```bash
bench/build/mono-bank.sh          # both corpora; reports in /var/tmp/rust2-bench-$USER/mono-bank/<corpus>/report.md
bench/build/mono-bank.sh moq
```

Instructions here are `perf stat --no-scale` summed over the CPU's core types. On a hybrid CPU, hyperfine's own count reads only one core type's counter, and perf's default scaling extrapolates each type's count to the whole run, which moved per-compile counts by up to 50% between identical builds; [vango-lib.sh](vango-lib.sh) and [perf-rustc.sh](perf-rustc.sh) count the same way now. With that, `share-control` matched `share` to the billion instructions in every row, and a second full moq run matched the first in every row but one (below).

Measured on 2026-12-13 on a 24-core Intel Core Ultra 7 270K Plus (8 performance and 16 efficiency cores), in billions of retired instructions, one run each (CPU and wall time moved up to 20% between `share` and its control, so they are left out). vango now builds third-party crates at opt-level 1, which is most of the cold builds; the bank and the workspace members stay at 0:

| scenario | moq `share` | moq `noshare` | moq `bank` | rust2 `share` | rust2 `noshare` | rust2 `bank` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| test-build | 3899 | 4162 (+6.7%) | 3894 (-0.1%) | 1400 | 1473 (+5.2%) | 1397 (-0.2%) |
| test-edit | 1066 | 1196 (+12.2%) | 1020 (-4.3%) | 220 | 247 (+12.3%) | 196 (-10.9%) |
| test-restore | 26 | 28 | 27 | 9 | 9 | 9 |
| build | 1329 | 1419 (+6.8%) | 1359 (+2.3%) | 1271 | 1327 (+4.4%) | 1282 (+0.9%) |
| edit-leaf | 18 | 21 | 17 | 9 | 9 | 9 |
| edit-hub | 47 | 48 | 48 | 20 | 21 | 21 |

The census, from `cargo test --no-run` at opt-level 0 with the listing on (which costs instructions of its own), in mono items and billions of instructions of the workspace's compiles:

| corpus | arm | libraries and binaries | their tests | the bank |
| --- | --- | ---: | ---: | ---: |
| moq | `share` | 163,488 items, 300 | 455,512 items, 824 | |
| moq | `noshare` | 239,585 items, 354 | 570,745 items, 911 | |
| moq | `bank` | 142,549 items, 289 | 412,734 items, 806 | 46,997 items, 41 |
| rust2 | `share` | 43,662 items, 87 | 65,933 items, 131 | |
| rust2 | `noshare` | 55,914 items, 99 | 87,167 items, 153 | |
| rust2 | `bank` | 33,686 items, 77 | 55,062 items, 122 | 16,573 items, 19 |

- Sharing is already on and already pays: turning it off costs 5 to 7% of a cold test build, 12% of an edited one, and 4 to 7% of a cold build, and leaves the incremental edits alone. `-Z share-generics=yes` is the stock baseline, so there is nothing to ship; `vango` must only never turn it off, and passes no such flag today.
- `-Z cross-crate-inline-threshold` changes nothing here: at opt-level 0 rustc makes only `#[inline]` functions cross-crate inlinable, which `never` keeps, and `always` makes a dependent copy each small non-generic function as a private local item instead of linking the one its crate exported (checked on a three-crate example), so it can only add work.
- The bank keeps 11,198 of moq's 28,762 candidate instances (1751 of them drop glue), and 4007 of rust2's 10,034 (565 drop glue): the rest sit behind private module paths, closures, or `impl` blocks no path from another crate reaches, which only rustc could instantiate for it. Those it keeps take 9 to 23% of the mono items out of the workspace's compiles, but the bank itself compiles 46,997 items (41G) on moq to save 29G, and 19G on rust2 to save 19G, since each instance pulls in everything it calls. So a cold test build comes out even, a cold `build`, with fewer workspace compiles to save in, costs more, and the saving shows only where the bank is already built: 46G (4.3%) of moq's edited test build and 24G (10.9%) of rust2's. The incremental edits do not move.
- Cache hit rates do not change: every arm restores all its actions from the daemon, each edit reruns the same actions give or take one, and the bank adds one action to a cold build. The first moq run was the exception: its `bank` `test-edit` gave every build-script run a new key, rebuilding `aws-lc-sys`'s C sources (126 actions, 1445G); neither a repeat of those steps nor the second full run reproduced it. [Changing job counts can cause this cache miss](https://github.com/kixel-ai/rust2/pull/1785), though the benchmark did not record them.
- The bank widens what a lockfile change rebuilds instead: it depends on 97 of moq's third-party crates, so a bump of any of them rebuilds all 12 members that load it, where today a bump rebuilds 4.3 of them on average, and 1 for the 19 crates a single member uses (rust2: 45 crates, all 4 members against 3.4, and 1 for 9). Generating the bank anew whenever the workspace's instances change would rebuild every member each time, so it would have to stay fixed per lockfile.
- Loading the bank into compiles takes `--extern force:` (a `-Z unstable-options` flag) where vango cannot edit sources, so a stock stable toolchain could not run it without `RUSTC_BOOTSTRAP`.

So the bank is not worth shipping on this evidence: under 5% of moq's warm test build, nothing cold, more on a cold build and on every lockfile bump, plus unstable compiler flags. Nightly-only injection was rejected on this measurement (2026-12-13); the benchmark and measurement stay here as the record.

## Proc-macro subtree

[proc-macros.sh](proc-macros.sh) measures what eliding moq-relay's proc-macro builds could save. A `RUSTC_WRAPPER` ([perf-rustc.sh](perf-rustc.sh)) counts each compile of a clean `cargo build -p moq-relay` at the corpus pin in retired instructions; the subtree is every proc-macro compile, every library compile reachable from one, and the build-script compile of a package all of whose library compiles are in it ([proc_macros.py](proc_macros.py)). It then builds moq-relay with [vango](/vango/README.md) cold, restores a wiped target through a peer daemon from the first one's hub (another host of the same triple), and does that again with an empty directory first on `PATH` (another checkout's dev shell, as `direnv` puts `.direnv/bin` there). Last, it reruns the subtree's cost for each moq `Cargo.lock` change since a date, on the pinned graph.

```bash
bench/build/proc-macros.sh                          # this checkout's vango; report in .tmp/proc-macro-bench/report.md
bench/build/proc-macros.sh "6 months ago" <rev>     # vango built at <rev>
```

Measured on 2026-12-12 on this 32-CPU host at load 10 to 26, one run each:

- The subtree is 46 of the build's 315 compiles and 132.9G of its 692G instructions (19.2%). usage-derive alone is 30.8G, more than either `syn` (14.3G for 3.x, 13.4G for 2.x); then serde_derive 8.8G and darling_core 8.8G. Expanding the macros is not in it: that runs inside each consumer's compile.
- Same triple, the remote cache already elides it for hosts with matching toolchain and Cargo home paths (keys name both, as for every registry crate): a peer restoring a wiped target ran no action, 5G instructions against 698G cold.
- With another directory first on `PATH`, vango at `97739077d` reran 77 actions for 104G: every build-script compile and run, every proc macro, and the binary, since a linking action keyed `PATH` itself. Keying the resolved linker by content instead, as vango-shim does, leaves only the 27 build-script runs, which may run any program on `PATH`: 5G, the cost of the plain restore.
- Cold on another triple, the whole subtree compiles: 132.9G here, about 28 CPU-s at the cold build's 4.7G per CPU-second, on each triple, once per change to it.
- In the six months to 2026-12-12, 34 of moq's 473 `Cargo.lock` commits changed a subtree package (a `syn` bump about monthly, usage-derive's own releases most often), rerunning 0.7 to 125G each and 1668G in all: about 355 CPU-s per triple over six months. The replay matches packages by name on the pinned graph, so a bump of one `syn` line also charges the other's consumers, and the total is an upper bound. One `rust-toolchain.toml` bump rebuilt everything on every triple, the subtree included.

So the cold cross-triple case is what eliding proc-macro builds could still save: for moq-relay, with three triples in the fleet (x86_64 Linux, aarch64 macOS, x86_64 Windows), at most about 710 CPU-s every six months, five cold vango builds of moq-relay (148 CPU-s each). That does not pay for a token-stream expansion cache, which would need its own substitution mechanism into stock rustc, byte-identical outputs, and consumer keys that no longer name the macro's `.so`. The maintainer dropped the cache on 2026-12-12: replaying another host's metadata cannot be byte-identical, since rustc checks each crate's SVH and host triple and a miss that mixes hashes fails with E0460, and running a macro twice does not prove it pure (`num_enum_derive` reads `Cargo.toml`). Upstream WASM proc macros ([vango-wasm-proc-macros](/quest/m3/vango-wasm-proc-macros.md)) are the remaining route to sharing the subtree across triples.

## Nix builds for moq

moq builds its release packages with crate2nix (`nix/crates.nix` on the generated `rs/Cargo.nix`), a derivation per crate so the Nix store itself is the cache, and dropped crane.
`just bench-nix` measures those builds (`moq-relay`, then `moq-cli`) against cargo through mbx, in retired instructions, at the moq pin, features, and rustflags in [nix.toml](nix.toml) and [nix.nix](nix.nix):

- `crate2nix`: moq's flake package as it is; [nix.nix](nix.nix) evaluates moq's overlay on its locked nixpkgs to the same derivation as `nix build github:moq-dev/moq#moq-relay`. It builds in a private store that substitutes only cache.nixos.org, so no moq crate comes from nix.moq.dev.
- `cargo-mbx`: `mbx build --release` outside Nix, with the same toolchain, a fresh target directory per build, and a private mbx store and config, with no remote cache and no incremental state, as a CI runner builds.

The scenarios run in order on each variant's store, so only the first is cold: `clean` builds the first package from nothing, `second-package` the second, `edit-hub` the first after a function appended to moq-net's crate root, and `lock-bump` the first after `cargo update` of one dependency (crate2nix also reruns `crate2nix generate`, as `just rs cargo-nix` does). `just bench-nix --variant NAME` runs one variant, `--patch FILE` applies a moq patch at the pin to measure a change before it can be pinned, and each run writes `target/bench/nix/<UTC time>/report.md`.

Measured on 2026-12-12 on a busy 32-CPU Ryzen 9 9950X, in billions of instructions, at moq [`1a0f186`](https://github.com/moq-dev/moq/commit/1a0f18616603d30f80480c8ee7197d3c1d5844eb), with mbx 2.0.1 and crate2nix 0.15.0:

| scenario | crate2nix | cargo-mbx | crate2nix over cargo-mbx | compiled (crate2nix / cargo-mbx) |
| --- | ---: | ---: | ---: | ---: |
| `clean` | 4410 | 3822 | +15% | 287 / 362 |
| `second-package` | 6231 | 4964 | +26% | 243 / 265 |
| `edit-hub` | 1990 | 1913 | +4% | 8 / 9 |
| `lock-bump` | 1485 | 1386 | +7% | 13 / 14 |
| total | 14154 | 12085 | +17% | |

crate2nix's total includes 37 billion instructions of Nix evaluation, the first of it populating the empty store; `crate2nix generate` took 3.5 CPU seconds at the pinned lockfile and 0.4 after the bump.

- In October (moq [`011402e`](https://github.com/moq-dev/moq/commit/011402e005f6c8efeff07c46535fa2cfa95f021e), mbx 1.x, before `nix/crates.nix` built proc macros and build scripts at opt-level 0 and dependencies to bitcode alone), unpatched crate2nix (14538) ran 50% over cargo-mbx (9692), crane 52% (14756), and crane-mbx 2% (9894). The moq rev, mbx, and harness all changed since, so only the ratios compare: the gap narrowed from 50% to 17%.
- `hostKeys` explained only part of it. crate2nix gave a crate one derivation for host and target, so `nix/crates.nix` compiled every crate a build script or proc macro anywhere in the workspace reaches (185 of `moq-relay`'s 288 crate derivations) to optimized machine code, where cargo compiles the target copy to bitcode alone and a host copy, only when that package needs one, at opt-level 0. [moq-dev/moq#11507](https://github.com/moq-dev/moq/pull/11507) builds host crates apart at opt-level 0 and every other dependency to bitcode, as cargo does (245 bitcode, 51 host, and the root in `moq-relay`'s 297), and cut crate2nix's total by 3.4%, leaving it 13% over cargo-mbx:

  | scenario | crate2nix | cargo-mbx | crate2nix over cargo-mbx | compiled (crate2nix / cargo-mbx) |
  | --- | ---: | ---: | ---: | ---: |
  | `clean` | 4091 | 3843 | +6% | 297 / 362 |
  | `second-package` | 6080 | 4981 | +22% | 249 / 265 |
  | `edit-hub` | 1996 | 1920 | +4% | 8 / 9 |
  | `lock-bump` | 1469 | 1391 | +6% | 13 / 14 |
  | total | 13673 | 12135 | +13% | |

  Measured on 2026-12-13 on an idle 32-CPU Ryzen 9 5900XT with `just bench-nix --patch` and that PR's `nix/crates.nix` diff at the same pin; cargo-mbx, which the patch does not touch, reran within 0.5% of its first total.
- Per-crate `perf stat -e instructions:u` attribution over `rustc` on both variants at that same pin explained almost all of the remaining 13% (+1538G, including 37G eval):
  - **`tikv-jemalloc-sys` C rebuild in `second-package` (~955G, 62% of the gap)**: `moq-cli` adds `extra_traits` to `libc`, changing `rust_tikv-jemalloc-sys.drv`'s input hash so `crate2nix` re-runs jemalloc's full C configure/make (`non-rustc`: 1105G in `crate2nix` against 19G in `cargo-mbx`, which restores `build.rs`'s output from cache because `build.rs` does not depend on `libc`).
  - **Binary root's own `lib` built without `-C linker-plugin-lto` (~232G across `clean`, `edit-hub`, and `lock-bump`, 15% of the gap)**: `moq-relay` has both a `lib` and a `bin`; `crate2nix` compiled its `lib` to machine code (274G) where cargo compiles it to bitcode alone (197G) for `moq-relay`'s `lto=fat` binary. That +77G was 100% of the `edit-hub` (+76G) and `lock-bump` (+78G) gaps.
  - **Host crates and build scripts missing `-C embed-bitcode=no` (~15-20G)**: cargo passes `-C embed-bitcode=no` to host builds; omitting it writes unused LLVM bitcode into host rlibs.
  - [moq-dev/moq#11606](https://github.com/moq-dev/moq/pull/11606) separates `tikv-jemalloc-sys`'s C build into a `libc`-free derivation wired through `JEMALLOC_OVERRIDE`, passes `-C linker-plugin-lto` for binary roots' `lib` targets (`rootTypes == null`), and adds `-C embed-bitcode=no` to host crates and build scripts. Measured on top of [moq-dev/moq#11507](https://github.com/moq-dev/moq/pull/11507) on 2026-12-13 on the same 32-CPU Ryzen 9 5900XT with `just bench-nix --variant crate2nix --patch`, it cuts crate2nix's total by 8.5% (13673G to 12513G), narrowing the gap to cargo-mbx (12135G) from +13% to **+3.1%**:

    | scenario | crate2nix | cargo-mbx | crate2nix over cargo-mbx | compiled (crate2nix / cargo-mbx) |
    | --- | ---: | ---: | ---: | ---: |
    | `clean` | 4008 | 3843 | +4.3% | 298 / 362 |
    | `second-package` | 5158 | 4981 | +3.6% | 249 / 265 |
    | `edit-hub` | 1919 | 1920 | -0.1% | 8 / 9 |
    | `lock-bump` | 1391 | 1391 | 0.0% | 13 / 14 |
    | total | 12513 | 12135 | +3.1% | |

  - The remaining +3.1% (+378G) is the structural price of a Nix derivation per crate: ~290G of stdenv/`buildRustCrate` phase overhead across 568 crate derivations (~0.51G per derivation), 37G of Nix evaluation, and ~50G of minor feature-resolution differences (such as `cargoFeatures` enabling `toml_edit/serde` on the host, adding a 6.3G host `serde_core` build in `clean` and `second-package`). `edit-hub` and `lock-bump` tie `cargo-mbx` within 0.1%.
- mbx serves none of the Nix builds: the sandbox keeps its store out unless one is mounted past it, as October's crane-mbx did at the cost of the sandbox's reproducibility.
- The upkeep crate2nix adds is `rs/Cargo.nix`, regenerated and committed with each lockfile or manifest change (`just check` fails while it is stale), at a few CPU seconds a regeneration.

## Dev dynamic linking and mbx's uncached compilations

Measured on 2026-11-27, outside `just bench`, on `nixos` (32 CPUs) while agents loaded it (load average 15 to 50), so instructions are the signal and CPU seconds only a guide.
Each row times `cargo nextest run --no-run` over the `test-edit` scenario's packages after the moq-net marker edit, at the corpus pin, on the pinned nightly, 3 or 4 runs each.
A run's instructions moved under 1% between runs.
Recommended: no setting changes. Dynamic linking cuts at most 5%, and mbx's learned incremental reuse, which the uncached compilations come from, is already the 84% win.

| configuration | instructions | CPU-s | linker CPU-s |
| --- | ---: | ---: | ---: |
| cargo, non-incremental (CI's `test-edit`) | 1021G | 526 | 35 |
| the same with `-C prefer-dynamic` | 1019G | 325 | 29 |
| cargo, incremental (a developer's default) | 164G | 76 | 31 |
| the same with `-C prefer-dynamic` | 163G | 88 | 30 |
| incremental, `-C prefer-dynamic -Z share-generics=n`, built by `cargo test --no-run` | 165G | 111 | 36 |
| the same with a dylib hub, also built by `cargo test --no-run` | 157G | 95 | 24 |

- The linker is 7% of a non-incremental rebuild's CPU time and about 40% of an incremental one's, but `-C prefer-dynamic` alone saves 0.2 to 0.6% of instructions: std is a small part of each link.
- The dylib hub is one generated `dylib` crate holding all 351 third-party libraries the tests link, with the features the build gives them, which kio and moq-sock name with `extern crate`. Third-party rlibs are 389 MB of the 635 MB the test binaries link. Against the row above it, built the same way, it cuts the linker's CPU time 33% but total instructions only 4.8%. Its test binaries do not start: a symbol that notify, inside the dylib, instantiates is undefined at load time, with or without `-Z share-generics=n`. It is not worth a generated crate in moq.

mbx 1.31.0, with a fresh cache of its own and no remote, in moq's own target:

| configuration | test build in a second worktree | first edit | later edits |
| --- | ---: | ---: | ---: |
| `learned_incremental` (mbx's default) | 685G | 1157G | 170G |
| `learned_incremental = false` | | 1042G | 1042G |
| `eager_incremental` | 1423G | 187G | 169G |
| `learned_incremental`, moq's tests reading `CARGO_MANIFEST_DIR` at run time | 216G | 1157G | 170G |

- mbx counts a compilation it ran without a cache lookup as `unconsulted`. These made up 72 to 73% of compiler time in a 2026-11-26 audit of this host and fedora, but they are not waste.
  Of nixos's 256 kept mbx sessions (77 hours to 2026-11-27), `no-prediction` took 273 CPU-minutes and `private-dependency` 200.
- `no-prediction` means mbx held no prediction matching the invocation, so it had no key to look up. 99% of that CPU time went to argument and environment sets no earlier kept session had recorded, such as a changed dependency graph, `check` after `build`, or a release or clippy build. Only 0.2 CPU-minutes went to results the local cache already held.
  A fresh `--target-dir` alone does not cause them: it took 501 hits of 502.
- `private-dependency` compilations are learned incremental reuse at work: every crate that links an edited crate compiles with private incremental state. Turning that off costs 6.1 times the instructions per edit. Its one cost is the first edit in each checkout: 11% more than a plain compilation, while it writes the state.
- `eager_incremental` writes private state up front: a new worktree's build costs 738G more and its first edit 970G less, 13% less for both together, but a checkout that never edits pays the 738G for nothing.
- 5 moq test targets miss mbx's cache in every new worktree because they read `env!("CARGO_MANIFEST_DIR")`, an absolute path. Reading it with `std::env::var` at run time, as nextest and cargo set it for tests, cuts that build 469G (68%), which leaves the default 1373G for the build and first edit against `eager_incremental`'s 1610G, so the fix belongs in moq.

### Vango across checkout and toolchain roots

On Fedora x86-64 (32 logical CPUs, rustc 1.98.1), the shared execution core restored
every matching action in these two graphs. A changed `env!("OUT_DIR")` still
invalidates the compile and a changed artifact invalidates its consumers. The
denominators below include those misses. The native-link integration test deletes
the producer before restoring all five actions and running the executable.

| Dev build | Cross-root hits before → after | Warm wall ms before → after | Warm user instructions, millions before → after |
| --- | ---: | ---: | ---: |
| rust2 `vango-graph` | 0/78 → 69/78 (88.5%) | 71 (69–72) → 72 (69–73) | 590.1 → 540.2 |
| moq `moq-net` | 0/103 → 96/103 (93.2%) | 138 (135–139) → 145 (139–147) | 1,372.0 → 1,241.7 |

Medians of five alternating fresh builds after one primer per arm, ranges in
parentheses. Both ran zero actions in every measured trial. The digest memo cut
work by 8% and 9% respectively. Wall time was flat on rust2 and rose 5% on moq.
Each build now also checks the paths that compilers probed beyond dep-info.
An intermediate `perf record -e instructions:u` profile showed JSON array and
integer decoding dominating stamp and trace handling. Grouping the loader probes
under one digest cut the rust2 warm run from 778 to 540 million instructions
while still checking each path. Before local stamps were separated from daemon publication, a separate `moq-relay` run rebuilt the
`httparse` script on every invocation because its rustc probe read a kernel
setting under `/sys`. That graph did not qualify as a warm no-op.

To reproduce, build release `vango` and `vangod` at
[the baseline](https://github.com/kixel-ai/rust2/commit/973b6bfd0bfd10aed90e7e3a73a3eb9881d2390e)
and release `vango` at the revision under test. Keep those binaries in separate
directories. Prepare `a` and `b` beneath a corpus directory, each with four children.

- `rust2` and `moq` contain tracked files at the baseline and
  [the moq pin](https://github.com/moq-dev/moq/commit/142b03bd5c8360444750872223b03db04b106978).
- `cargo` contains links to the populated Cargo `registry` and `git` directories.
- `toolchain` contains copies of `bin` and `lib` from one relocatable rustup toolchain
  with rust-src. Check that each `bin/rustc --print sysroot` names its own copy.

Run the following from the repository root. The script disables incremental
compilation, uses a new baseline daemon for each project and arm, checks the
libraries, and writes the verbose build logs and perf counters under the printed
run directory. Wall time includes the perf launcher. Inspect the second target's
`vango/.explain/build-dev.json` for input changes and their downstream effects.

```sh
nix develop .#build-experiments --command quest gate bash bench/build/vango-roots.sh CORPUS BEFORE_BIN AFTER_BIN
```

### Incremental seeds in vango

On 2026-12-13 the first moq-net marker edit after restoring a second checkout took **206G instructions** with 38 local seed hits. The next edit took 188G. The historical Cargo + mbx measurements above were 1157G and 170G.

| Release Vango | First edit | Next edit | First edit CPU-s | Next edit CPU-s |
| --- | ---: | ---: | ---: | ---: |
| Host and guest remaps | 1187G | 188G | 228.4 | 48.1 |
| Guest remap only | 206G | 188G | 88.1 | 52.2 |

The first debug sample counted 1352G including the daemon. The release control still cost 1187G excluding the daemon (19G separately). Both release runs restored 790 of 853 actions in the second checkout. Each first edit ran 45 actions with 808 fresh, zero cached and 38 seed hits, but rustc hashes every `--remap-path-prefix` for incremental reuse. The host prefix changed between checkouts. With both prefixes, stable 1.98.1 reported hard-linked files **and** “completely ignoring cache because of differing commandline arguments” on all three fixture sessions. With just the guest prefix it accepted all three. The pinned nightly also passed a cross-checkout kla edit with `-Zincremental-verify-ich`.

One sample per cell on a hybrid Intel host, using the pinned nightly, corpus revision, test packages and marker below. Ubuntu denied user namespaces, so the builds ran as an unprivileged user on XFS in KVM. Host `perf stat --no-scale -I 250 -e instructions:uG` summed raw user instructions on both core types for the eight build vCPU threads between edit markers. Two other vCPUs ran the daemon separately. CPU seconds include the client and children. First-edit wall time rose from 65.6 to 84.5 s, with daemon work rising from 19G to 24G. The historical mbx runs used a different host.

Build `vango` and `vangod` with `cargo build --release --locked -p vango -p vangod`, then run `nix develop .#build-experiments --command quest gate bench/build/vango-seed.sh target/release vango` on Linux with unprivileged user namespaces, reflinks and instruction counters. This uses the same packages, marker and nightly as the shim measurement below. It checks that the launch table reports mounted tests, sets aside any local sessions from the second checkout’s restore and measures the first and subsequent edits separately. Compare the daemon’s change in local hits with the number of cached actions in each build log to distinguish seed restores from action hits.

### Daemon contention at 32 jobs

Fedora, x86-64, 2026-12-15. Release builds against the parent of the concurrency change. Each cell gives before → after. CPU and peak RSS are per daemon, over the full run. Wait sums time blocked acquiring the store index mutex across workers, so it can exceed wall time.

| Workload | CPU (s) | Index wait (s) | Local p99 (ms) | Hub p99 (ms) | Busy | Peak RSS (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Shim, one build at a time | 7.96 → 5.25 | 38.22 → 7.63 | 109.8 → 22.6 | — | 0 → 0 | 45.9 → 47.3 |
| Two builds sharing one socket | 9.08 → 6.66 | 32.34 → 9.46 | 220.4 → 69.1 | — | 0 → 0 | 41.1 → 47.5 |
| Loopback importer | 0.52 → 0.20 | 0.25 → 0.20 | 0.78 → 0.43 | 18.1 → 6.9 | 0 → 0 | 18.7 → 19.6 |
| Loopback Hub including seeding | 0.54 → 0.29 | 0.33 → 0.14 | — | — | 0 → 0 | 14.0 → 16.3 |

For the shim, run [vango-shim.sh](vango-shim.sh) in the dev shell with its ordinary four legs and `jobs=(-j 32)` in the build function. For the shared run, start an empty daemon and launch its two worktrees together with separate wall reports, wait for both builds and flush, remove both targets, then repeat against the warm daemon. Time each successful Get from before acquiring the reply buffer through Finish, including client file restoration. Read CPU from `/proc/PID/stat` fields 14 and 15 and peak RSS from `VmHWM` before stopping the daemon. For both binaries, log elapsed nanoseconds around `Store::state` lock acquisition, microseconds per Get grouped by whether it imported, and every Busy reply to a private file. Use nearest-rank p99.

For loopback, seed 128 public keys on a separate Hub, each with four independent 256 KiB random blobs. Issue four simultaneous Gets for each of eight keys per wave on one empty importing daemon, then repeat all 16 waves warm. Finish each hit immediately, measuring import and local lookup without a client file copy. The importer stages all four blobs on a cold hit. The second pair in reverse order gave 57.3 → 9.9 ms cold and 0.66 → 0.63 ms warm. Sharing one import per key cuts duplicate HTTP and staging work. Two concurrent blob requests overlap within each import.

Treat build tails as noisy. In development the paired p99 rose from 220 to 455 ms once. Replaying identical worktrees in after/before/before/after order gave 59/77/568/130 ms, with no Busy replies and peak RSS below 67 MiB throughout. This gives little evidence for changing reactor threads, socket limits or observation retention. The local preflight trades a client hash pass for avoiding duplicate transfers. Daemon CPU excludes that client work.

### Incremental seeds in vango-shim

On 2026-12-12 on `nixos`, the pinned nightly's first moq-net marker edit without a local session took **283G instructions** with 38 local seed hits. The next edit took 261G. The historical mbx first edit above took 1157G. These are separate runs, one sample per vango edit. The shim still pays to restore and republish the sessions on the first edit (49.0 s wall and 16.35 daemon CPU-s, against 17.7 s and 2.08 daemon CPU-s on the next edit). Cargo's CPU time omits detached compilers.

Run `cargo build --release --locked -p vango-shim -p vangod`, then `nix develop .#build-experiments --command quest gate bench/build/vango-seed.sh target/release` on a Linux host with instruction counters. The script builds the test packages in two worktrees, including moq-relay and moq-tokio tests embedding `CARGO_MANIFEST_DIR`. Their host paths still change, so a restore can include recompiles. It sets aside any sessions these created before timing the marker edit to isolate seeding. The measurement above did this after two ordinary edits in the second worktree, with both worktrees' seeds available.

### vango-shim against mbx

**No parity yet** (2026-12-22). The shim loses to mbx on restoring a second worktree, the case a shared cache exists for, on every host and every corpus with a crate reading `OUT_DIR`. On Linux it also costs up to 1.13× mbx on the cold builds below and 1.33× on repeat edits. It beats mbx on the first edit after a restore everywhere and passes the correctness and resource limits.

[vango-mbx.py](vango-mbx.py) gives each arm an empty private cache, builds worktree a (`cold`), builds worktree b (`restored`), then rewrites a marker in b's hub crate twice (stock Cargo, with nothing to restore, edits a, where its cold build left incremental state). CPU and instructions include the daemon and detached uploads. Private mbx stores use the fleet's incremental and path-sharing settings, without its scheduler or collector.

Linux x86-64, billions of retired instructions, kernel included. One run per cell. Load is the one-minute average as each cache's legs started, and 3–13 for the Cargo column, which ran later. Unix hosts build without debug info, as their user-level Cargo config says.

| Host, load | Workload | Leg | Cargo | mbx 2.4.0 | shim | shim / mbx |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| fedora, 10–16 | moq-relay `check` | cold | 479 | 489 | 525 | 1.07× |
| | | restored | | 7.0 | 185 | 26× |
| fedora, 10–14 | moq-relay `build` | cold | 765 | 755 | 816 | 1.08× |
| | | restored | | 8.1 | 381 | 47× |
| fedora, 15–24 | moq test build | cold | 2179 | 2109 | 2379 | 1.13× |
| | | restored | | 485 | 1626 | 3.4× |
| | | first edit | 229 | 1150 | 319 | 0.28× |
| | | next edit | 209 | 237 | 302 | 1.28× |
| desktop, 23–31 | rust2 vango crates, all targets | cold | 985 | 975 | 1057 | 1.08× |
| | | restored | | 106 | 473 | 4.5× |
| | | first edit | 55 | 295 | 84 | 0.29× |
| | | next edit | 55 | 64 | 86 | 1.33× |
| desktop, 17–21 | the same under fused `clippy-driver` | cold | 990 | 982 | 1062 | 1.08× |
| | | restored | | 108 | 481 | 4.4× |
| desktop, 9–16 | rust2 driver binaries | cold | 460 | 455 | 485 | 1.07× |
| | | restored | | 258 | 394 | 1.5× |
| | | first edit | 23 | 282 | 37 | 0.13× |
| | | next edit | 22 | 282 | 29 | 0.10× |
| fedora, 32–40 | `just ts moq` | cold | | 611 | 612 | 1.00× |
| | | restored | | 220 | 460 | 2.1× |
| fedora, 29–72 | `just ffi test`, `api_*` | cold | | 8058 | 8327 | 1.03× |
| | | restored | | 6311 | 7578 | 1.20× |
| fedora, 17–24 | moq-net with cargo-fuzz's sancov flags | restored | | 3.0 | 85 | 28× |
| desktop, 17 | rust2-std tests, `wasm32-wasip1` | restored | | 0.8 | 0.7 | 0.9× |
| desktop, 1 | rust2-std tests, native | restored | | 0.7 | 0.7 | 1.0× |
| desktop, 1 | one `trybuild` case | restored | | 1.5 | 27 | 18× |

A second moq test build differed by at most 1.5% in every cell. Linux ARM64 repeated the moq-relay `check` restore at 6.4G against 185G under load 88–116.

macOS (M-series, 15 CPUs, mbx 2.2.0, load 2–16) and Windows (MSVC developer shell, mbx 2.4.0, no load average to record) have no instruction counts here, so these are CPU seconds.

| Workload | Leg | macOS mbx | macOS shim | Windows mbx | Windows shim |
| --- | --- | ---: | ---: | ---: | ---: |
| moq-relay `check` | cold | 113 | 124 | 165 | 156 |
| | restored | 3.5 | 40 | 4.2 | 77 |
| moq-relay `build` | restored | 3.3 | 61 | | |
| moq test build | cold | 389 | 462 | 702 | 700 |
| | restored | 88 | 327 | 409 | 501 |
| | first edit | 179 | 73 | 362 | 113 |
| | next edit | 73 | 69 | 112 | 116 |
| rust2 vango crates | restored | 30 | 122 | 230 | 247 |
| | first edit | 45 | 20 | 178 | 61 |
| rust2-std tests, native link | restored | 0.5 | 0.4 | 0.3 | 0.2 |

- **`OUT_DIR` causes the restore gap.** In moq-relay's `check`, only `serde_core`, `serde`, `thiserror`, `rustversion`, `ref_cast` and `oid_registry` read it, and it is the only path into the worktree that any dep-info names. The shim keys its raw value, so those six and their dependents miss: 52 of 345 actions. mbx points `OUT_DIR` at a content-addressed directory every worktree shares. The std rows, which have no such crate, hit completely on all three systems, native links included.
- **Edits:** stock Cargo's own incremental rebuild stays cheapest: 209G for a repeat moq edit, against mbx's 237G and the shim's 302G. The shim's gain is that a new worktree's first edit needs no state of its own.
- **Bypasses:** no rustc or linker flag was refused, including `-Wl,-rpath` on the drivers, which mbx still leaves uncached. Three kinds of action do run uncached. Compiler probes (3 in moq-relay) do so by design. `aws-lc-sys` reruns 142 assembler and 8 preprocessor calls in every worktree, because its script never restores whole. Outside a Visual Studio developer shell, every MSVC link does: 55 in moq-relay's `check`, all of which mbx restored.
- **Limits:** peak daemon RSS was 71 MiB over 41 runs, against the 256 MiB limit. No stored blob was damaged. All `api_*` fixtures passed cold and restored with no stall, and `trybuild`'s diagnostics matched stock Cargo's.
- **Remote:** a third worktree restored moq-relay's `build` through a loopback hub with 263 remote hits. Over 278 blobs, none missing, a get took 40.6 ms on average, 26.6 ms at the median and 380 ms at p99, including decompression, hashing and the write, at load 24–39. This excludes a network. A `vangod` with a timer around `Client::get_blob` in `remote/hub.rs` logged it, as the daemon reports no latency.
- **Linking:** `-Wl,--threads=1` cut linker CPU 26% (21.6 → 16.0 s over 122 links, three alternating pairs within 0.6%), not the 48–50% expected. The shim caches links carrying the flag but, unlike `vango`, does not add it.

Build `vangod` and `vango-shim` with `cargo build --release --locked -p vangod -p vango-shim` and copy them out of `target/`, which mbx may evict. Then run each workload on its own, adding `--hub` for the remote leg:

```sh
nix develop .#build-experiments --command quest gate bash -c 'python3 bench/build/vango-mbx.py moq-check \
    --release BIN --mbx "$(dirname "$(mbx setup --status | sed -n "1s/.*: //p")")" --toolchain "$RUST2_BENCH_NIGHTLY" --out OUT'
```

The driver workload needs the `driver` shell and `ts-moq` and `ffi-api` the default one, each with `--toolchain "$RUST2_TOOLCHAIN/bin"` and perf on `PATH`. The rust2 crates use the stable toolchain, so they omit it. Windows runs under `mise exec --` with a developer shell's variables and `nightly-2026-11-12`.

### Cross-host incremental seeds over Tailscale

**No-go for automatic main sync** (2026-12-13). A host with a matching local observation pays for the same compile either way. Even against a seed one source change behind, publishing and fetching a fresh snapshot cost more wall time than it saved in this sample. A pre-existing object can help a cold host. The measurements don't establish a fleet CPU and wall win for creating and distributing those objects.

One public `moq-net` dev library session was 169,234,477 file bytes, or 66,272,540 bytes as tar compressed with `zstd -1 -T1` (0.289 s wall, 0.416 CPU-s). Over a direct Tailscale connection from Linux ARM64 to a Linux x86-64 temporary file and back, one established SSH stream took 1.779 s to store and 1.610 s to fetch. Separate SSH calls including startup took 1.904 and 1.911 s and the returned SHA-256 matched. This measures transport only. The peer never ran rustc. Reuse below was on the original ARM host with identical target, compiler, flags, checkout, Cargo home, dependency and sysroot paths. Cross-host reuse needs those to match, including paths inside the mount namespace.

Each row is the median of three marker edits, rotating order on a shared host. Times include staging and compiling, before network and compression. CPU is user plus system, instructions are for the build only.

| Available seed | Stage (ms) | Wall (s) | CPU-s | Instructions (G) |
| --- | ---: | ---: | ---: | ---: |
| Matching local reflink | 14 | 2.33 | 1.87 | 7.94 |
| Previous source reflink | 8 | 4.53 | 2.61 | 11.86 |
| Returned matching archive | 233 | 2.20 | 2.08 | 7.93 |

The 14 ms clone is close to the earlier 17 ms reference. Matching local wall ranged from 2.19 to 8.51 s, so don't credit the archive with a faster compile. Adding the established fetch gives 3.81 s, or **5.88 s** including compression and upload, at least **2.49 CPU-s** before SSH, peer and Tailscale CPU. An empty session took 10.08 s and 9.99 CPU-s once with dependencies already built. An on-demand hit could beat that, but only the first edit without a session needs a seed. The shim ranks local observations by matching input digests, newest first on ties. These cases isolate the available choices without timing daemon lookup or assuming every edit gets a stale seed.

In the week ending 2026-12-14 03:00 UTC, the ARM builder's moq reflogs showed seven distinct local commits touching `rs/moq-net/src` against 81 first-parent changes there on main. Count unique hashes for ordinary `commit:` entries in `git log -g --all --format='%H %gs'` and compare `git log --first-parent origin/main`, both restricted to that path and window. This is a host activity proxy. Reflogs can expire and commits count neither uncommitted builds nor cache misses. Publishing every such change at this size would upload 5.37 GB and spend 34 CPU-s compressing per week for this library alone. Even seven empty-session hits would save only about 55 compile-and-stage CPU-s before publication and transport. Seven stale-session hits would save under four.

To reproduce in the build-experiments shell, use [moq.toml](../../moq.toml)'s `build_rev` and the pinned nightly (rustc 1.101.0-nightly, 1a2c4797e) on Linux under `unshare -rm`. With wrappers unset, run `CARGO_INCREMENTAL=0 cargo rustc --locked -p moq-net --lib -- -Cincremental="$PWD/../seed" -Zincremental-info`. Move the resulting directory aside. Repeat with just `rs/moq-net/src` from the parent of [the last moq-net change](https://github.com/moq-dev/moq/commit/9bf34b20dd) (touch the crate root after restoring older files so Cargo recompiles), then restore the pin. Stream the compressed pinned directory to a temporary object over SSH, timing from peer readiness to write acknowledgement and then through the last returned byte. For each [marker edit](edit.sh) of `rs/moq-net/src/lib.rs`, restore each seed into the same empty location with `cp -a --reflink=always` or `zstd -dc received.zst | tar --no-same-owner -xf -`. Touch the root before each build, time staging and `perf stat -e instructions:u` around the same Cargo command separately, and move the updated session away after each build.

## Cranelift for moq's CI

Recommended on 2026-10-25: moq's CI keeps building its tests with LLVM, since 42 of its 5418 tests fail under Cranelift.
At the pin [#646](https://github.com/kixel-ai/rust2/pull/646) moved to on 2026-11-07, 58 of 6379 fail: 27 that catch a panic and 31 on the intrinsic ([rustc_codegen_cranelift#1712](https://github.com/rust-lang/rustc_codegen_cranelift/issues/1712)). The numbers below are the 2026-10-25 run's. No retrial is planned once upstream fixes both: the saving below is the ceiling, and unwinding can only lower it.

- 23 catch a panic, which the Cranelift backend that ships with nightly cannot unwind: it builds every panic as an abort (unwinding is a flag on cg_clif's own build, off by default: [rustc_codegen_cranelift#1567](https://github.com/rust-lang/rustc_codegen_cranelift/issues/1567)).
- 19 abort on an x86 SIMD intrinsic it does not implement, `llvm.x86.sse2.pmulhu.w` ([rustc_codegen_cranelift#1712](https://github.com/rust-lang/rustc_codegen_cranelift/issues/1712), under the SIMD tracker [#171](https://github.com/rust-lang/rustc_codegen_cranelift/issues/171)). moq's CI runs on aarch64, whose intrinsics this x86 benchmark does not try.

The `cranelift` variant's `build` numbers are for that abort build too.
Since moq moved its crypto onto rind, the variant builds rind with LLVM: its `naked_asm!` takes `sym` operands, which Cranelift cannot compile yet ([rustc_codegen_cranelift#1620](https://github.com/rust-lang/rustc_codegen_cranelift/pull/1620)).

Even passing, it would save little where CI spends its time.
CPU seconds from the [PR run](https://github.com/kixel-ai/rust2/actions/runs/40235946635) (4 CPUs; an A/A control on that run stayed within 3%):

| CI build | nightly | cranelift | change |
| --- | ---: | ---: | ---: |
| cold cache: `test-build` + `test-run` | 475 + 170 = 645 | 366 + 203 = 569 | -12% |
| warm cache: `test-edit` + `test-run` | 219 + 170 = 389 | 169 + 203 = 372 | -4% |

Cranelift builds the tests 23% cheaper but runs them 19% dearer, and the 42 failing tests abort early, so its run cost is a floor.
Wall time falls 8% either way.
moq's CI is usually warm: its compilation cache serves every dependency, and switching backends would miss that cache once.

## Attribution

After the timed variants, one nightly build per corpus (clean, then each edit) records cargo's build analysis log with section timings and rustc's self-profile.
The report splits the unit-seconds of each step by kind of unit (build script compile and run, proc macro, dependency, workspace lib, binary) and by compiler section (frontend, codegen, link), and adds macro and proc-macro expansion time and the costliest queries.
Each edit step also lists its rebuilt units: whether a source file changed or only a dependency, the wall seconds each held the critical path, and rustc's self-time by stage.
Self-profiling slows the build a little, so read this section for shares, not absolute times.

The stages map onto upstream's levers:

- **expand & resolve**: parsing, macro expansion, name resolution, and HIR lowering, which rerun in full for every rebuilt crate.
- **analysis**: every other query, chiefly type and borrow checking and MIR; the parallel frontend spreads it across threads.
- **metadata** and **incremental**: writing the crate's metadata, and loading and saving the incremental cache.
- **mono** and **backend**: monomorphization and partitioning into codegen units, then building and running LLVM; a faster backend (Cranelift, TPDE) shrinks only the backend.
- **link**: the rlib archive or the final link, where mold and wild apply.

Units rebuilt only for a dependency are what relinking without rebuilding would skip, so their critical-path seconds, less the final link, bound that saving.

#### Quiet-host ten-pair run (Vango with Clippy; not matched)

On 2026-12-18 UTC on quiet `desktop` (x86-64 Linux), `vango-tail.sh` ran ten alternating cold pairs per corpus and linker at dev opt-level 0. Odd pairs ran Vango first and even pairs Cargo first. Each linker ran in its own ten-pair batch. All 80 builds completed, and all 40 Vango traces were complete and cold.

**Not a matched stock-rustc comparison:** this run executed after `#1961` made Clippy with denied warnings the `vango test` default, while a merge had dropped `--no-clippy --allow-warnings` from `vango.sh`. Vango therefore compiled workspace crates through `clippy-driver` (running lint passes with MIR optimizations disabled) while Cargo ran stock `rustc`. The [shared-host experiment](#matched-cold-builds-with-early-isolated-links) restores `--no-clippy --allow-warnings`. The ratio and differences below are computed per pair before taking the median. Wall times are seconds, with ranges in parentheses.

| Linker | Corpus | Cargo (rustc) wall | Vango (Clippy) wall | Vango − Cargo | Vango / Cargo |
| --- | --- | ---: | ---: | ---: | ---: |
| LLD | rust2 | 17.15 (15.76–22.15) | 21.07 (19.47–23.34) | +3.73 (+0.48–+6.24) | 1.226 (1.022–1.365) |
| LLD | moq | 44.21 (39.66–56.24) | 49.94 (42.73–54.98) | +4.82 (−10.51–+10.22) | 1.110 (0.813–1.235) |
| GNU | rust2 | 17.20 (16.76–19.49) | 21.37 (21.10–22.38) | +4.13 (+2.01–+5.54) | 1.241 (1.103–1.329) |
| GNU | moq | 46.60 (43.52–69.66) | 53.68 (47.98–79.35) | +7.22 (+2.19–+13.20) | 1.153 (1.043–1.245) |

In that Vango-with-Clippy run, zero-preparation and early-readiness bounds for rust2 were identical at 0.122 s (LLD) and 0.103 s (GNU); for moq, zero-preparation savings were 0.467 s (LLD) and 0.482 s (GNU), and early-readiness bounds were 0.880 s (LLD) and 1.972 s (GNU). Median CPU seconds for Cargo (rustc) versus Vango (Clippy) plus daemon were 153.5 versus 165.4 (LLD rust2), 352.0 versus 382.8 (LLD moq), 161.5 versus 164.2 (GNU rust2), and 405.9 versus 416.8 (GNU moq). Median retired instructions in billions were 991.1 versus 1,072.2, 2,124.6 versus 2,323.8, 1,066.1 versus 1,120.5, and 2,400.8 versus 2,522.6 in the same order.

#### Matched cold builds with early isolated links

**Starting isolated links early left both corpora slower than Cargo at the median.** On 2026-12-19–20 UTC, [vango-tail.sh](vango-tail.sh) ran the [baseline](https://github.com/kixel-ai/rust2/commit/9c61bb78eed5194d994711b9f07bc745afbb677f) and then the [overlap experiment](https://github.com/kixel-ai/rust2/commit/24bbd319285c4928e3df7a5dcc68ef703cb8a76d) on `desktop` (x86-64 Linux). Each ran LLD then GNU ld, rust2 then moq, ten pairs per combination. Odd pairs ran Vango first, even pairs Cargo first. Both used stock rustc, 32 jobs and dev opt-level 0. Both batches ran through `quest gate` on a shared host. For a parity measurement, follow the [quiet-host procedure](#time-after-the-scheduling-barriers) at each revision. In the second batch replace `copy_tree "$root" "$src"` in the rust2 case of [vango.sh](vango.sh) with `mkdir -p "$src" && git -C "$root" archive 9c61bb78e | tar -x -C "$src"` to hold the workload fixed. Both used the same [moq revision](https://github.com/moq-dev/moq/commit/142b03bd5c8360444750872223b03db04b106978). A directory comparison confirmed both source trees matched across batches.

All 160 builds succeeded. All 80 Vango traces were complete, used `rustc` and had no cache hits. Ordered target names, group executables, isolation reasons and dispatch IDs matched across every pair of Vango runs for each corpus and linker. Both schedulers waited for the binary digest before compiling an integration test that depends on it.

Values are medians (minimum to maximum). Differences (Vango minus Cargo) and ratios (Vango divided by Cargo) are computed within pairs. G counts billions of retired instructions. Build columns exclude the daemon. The [two bounds](#time-after-the-scheduling-barriers) hold durations fixed. To analyze overlapping runs, use the [experimental analyzer](https://github.com/kixel-ai/rust2/blob/24bbd319285c4928e3df7a5dcc68ef703cb8a76d/bench/build/vango-tail.py) with `--count`. It uses the later of the last compile and last link as the finish. Zero preparation moves each link to the earlier of its actual start and the last compile. Immediate readiness starts each at its last member's completion.

| Corpus | Scheduler | Cargo s | Vango s | Paired Δ s | Paired ratio | Zero saving s | Immediate saving s |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| rust2 LLD | Baseline | 14.89 (14.48 to 19.05) | 18.52 (17.45 to 25.98) | 3.37 (2.67 to 11.50) | 1.224 (1.176 to 1.794) | 0.099 (0.081 to 0.194) | 0.099 (0.081 to 0.194) |
| rust2 LLD | Overlap | 14.65 (14.37 to 16.06) | 17.68 (17.38 to 18.31) | 2.95 (2.05 to 3.66) | 1.201 (1.127 to 1.249) | 0.089 (0.073 to 0.096) | 0.089 (0.073 to 0.096) |
| rust2 GNU | Baseline | 18.90 (16.43 to 32.68) | 21.54 (19.98 to 43.54) | 4.85 (2.36 to 10.86) | 1.245 (1.123 to 1.332) | 0.118 (0.082 to 0.438) | 0.118 (0.082 to 0.438) |
| rust2 GNU | Overlap | 19.74 (15.74 to 23.81) | 22.86 (20.17 to 28.61) | 3.65 (-1.89 to 10.71) | 1.184 (0.916 to 1.598) | 0.104 (0.083 to 0.139) | 0.104 (0.083 to 0.139) |
| moq LLD | Baseline | 39.86 (37.83 to 47.38) | 45.71 (40.22 to 55.03) | 3.57 (-2.43 to 12.94) | 1.084 (0.949 to 1.342) | 0.420 (0.381 to 0.833) | 0.770 (0.647 to 1.211) |
| moq LLD | Overlap | 38.06 (37.46 to 43.08) | 41.01 (39.44 to 46.59) | 2.23 (-0.97 to 8.57) | 1.059 (0.978 to 1.225) | 0.381 (0.351 to 0.425) | 0.666 (0.637 to 0.727) |
| moq GNU | Baseline | 54.43 (40.72 to 79.02) | 60.87 (44.69 to 90.87) | 3.83 (-18.14 to 23.02) | 1.088 (0.770 to 1.389) | 0.484 (0.376 to 1.155) | 2.061 (1.568 to 3.540) |
| moq GNU | Overlap | 41.02 (39.87 to 54.91) | 44.44 (44.11 to 59.51) | 4.31 (-10.56 to 18.30) | 1.108 (0.808 to 1.444) | 0.369 (0.348 to 0.733) | 1.684 (1.622 to 2.483) |

| Corpus | Scheduler | Cargo CPU s | Vango CPU s | Daemon CPU s | Cargo G | Vango G | Daemon G |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| rust2 LLD | Baseline | 146.3 (142.7 to 162.4) | 154.2 (148.7 to 178.9) | 2.1 (2.0 to 2.4) | 984.0 (983.0 to 985.7) | 1040.1 (1038.3 to 1041.7) | 8.0 (7.9 to 8.1) |
| rust2 LLD | Overlap | 143.7 (142.3 to 148.7) | 149.5 (148.7 to 151.8) | 2.0 (2.0 to 2.1) | 983.4 (983.0 to 986.4) | 1039.1 (1038.1 to 1039.7) | 8.0 (7.9 to 8.1) |
| rust2 GNU | Baseline | 169.1 (157.1 to 207.8) | 164.0 (156.2 to 215.0) | 2.1 (2.0 to 2.7) | 1060.8 (1060.2 to 1089.7) | 1091.7 (1089.6 to 1114.6) | 7.7 (7.6 to 8.2) |
| rust2 GNU | Overlap | 169.8 (155.6 to 185.0) | 168.7 (156.5 to 185.6) | 2.1 (2.0 to 2.3) | 1060.7 (1060.0 to 1061.8) | 1090.4 (1089.8 to 1091.3) | 7.7 (7.6 to 7.8) |
| moq LLD | Baseline | 340.5 (328.2 to 371.7) | 360.3 (340.5 to 406.1) | 4.3 (4.0 to 4.5) | 2106.2 (2098.9 to 2116.1) | 2225.2 (2214.0 to 2241.6) | 16.1 (16.0 to 16.4) |
| moq LLD | Overlap | 333.9 (325.2 to 348.9) | 345.4 (338.6 to 370.6) | 4.1 (3.9 to 4.3) | 2102.9 (2099.1 to 2131.9) | 2217.9 (2211.8 to 2240.0) | 16.2 (16.0 to 16.4) |
| moq GNU | Baseline | 442.9 (377.3 to 526.3) | 437.9 (374.2 to 539.3) | 4.5 (3.8 to 5.3) | 2387.5 (2366.5 to 2466.9) | 2424.6 (2405.6 to 2500.7) | 15.3 (15.0 to 15.8) |
| moq GNU | Overlap | 380.2 (370.5 to 444.6) | 374.4 (370.0 to 442.3) | 3.9 (3.8 to 4.3) | 2369.9 (2364.6 to 2390.6) | 2406.3 (2404.7 to 2416.0) | 15.0 (14.9 to 15.3) |

| Corpus | Scheduler | Split Δ s | Tail Δ s | Vango overhead s | Required lead s | Zero gap s | Immediate gap s |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| rust2 LLD | Baseline | 1.18 (0.66 to 8.97) | 1.94 (1.83 to 3.15) | 0.19 (0.17 to 0.25) | 2.07 (1.97 to 3.29) | 3.26 (2.58 to 11.38) | 3.26 (2.58 to 11.38) |
| rust2 LLD | Overlap | 0.96 (0.03 to 1.65) | 1.84 (1.81 to 1.93) | 0.19 (0.15 to 0.23) | 1.99 (1.95 to 2.05) | 2.86 (1.95 to 3.56) | 2.86 (1.95 to 3.56) |
| rust2 GNU | Baseline | 0.20 (-1.20 to 3.70) | 3.47 (3.23 to 6.74) | 0.20 (0.17 to 0.82) | 3.62 (3.35 to 7.17) | 4.74 (2.24 to 10.58) | 4.74 (2.24 to 10.58) |
| rust2 GNU | Overlap | -0.27 (-5.37 to 6.25) | 3.41 (3.16 to 4.34) | 0.18 (0.15 to 0.28) | 3.52 (3.29 to 4.53) | 3.54 (-1.99 to 10.57) | 3.54 (-1.99 to 10.57) |
| moq LLD | Baseline | 1.61 (-2.96 to 9.33) | 1.33 (-5.53 to 6.52) | 0.55 (0.37 to 0.99) | 1.71 (-4.87 to 7.30) | 3.15 (-3.27 to 12.56) | 2.82 (-3.60 to 12.22) |
| moq LLD | Overlap | 0.75 (-0.60 to 5.01) | 1.23 (-2.87 to 3.26) | 0.51 (0.39 to 0.56) | 1.58 (-2.39 to 3.56) | 1.86 (-1.32 to 8.19) | 1.57 (-1.66 to 7.91) |
| moq GNU | Baseline | 1.54 (-7.10 to 5.71) | 4.99 (-16.27 to 16.10) | 0.63 (0.39 to 1.46) | 5.35 (-15.72 to 17.31) | 3.40 (-18.62 to 22.09) | 2.17 (-20.07 to 20.14) |
| moq GNU | Overlap | 0.41 (-7.35 to 4.15) | 3.38 (-3.58 to 13.84) | 0.48 (0.39 to 0.60) | 3.80 (-3.22 to 14.15) | 3.94 (-10.95 to 17.91) | 2.66 (-12.26 to 16.53) |

In all 40 overlap runs, three isolated links on rust2 or seven on moq started before the last compile. On rust2 the last compile belonged to the last link in every run. On moq the isolated moq-relay integration test finished last in three baseline LLD pairs. The nine-member moq-crypto group finished last in the other baseline runs and every overlap run. Its membership still depends on later captures.

Even immediate readiness left median paired gaps of 2.86 s and 3.54 s on rust2 and 1.57 s and 2.66 s on moq (LLD and GNU ld respectively) in the overlap batch. These are medians of paired residuals. The host was shared and the scheduler batches ran separately. The median paired gap shrank in three series and grew on moq with GNU ld, where Cargo itself went from a median 54.43 s to 41.02 s. The spreads overlap. These runs establish neither a repeatable wall-time improvement nor parity.

**Cold-build parity with Cargo is unproven.** These last shared-host runs left Vango slower at the median in every series, and no further runs are planned: on 2026-12-22 the maintainer accepted these numbers and dropped the quiet-host rerun.

We reverted the scheduler experiment because it left the critical groups waiting. It released only targets whose own objects ruled out sharing. All other captures still had to be examined together for constructor-bearing archives and symbol collisions. The scheduler already waits for each test's transitive archives before compiling it.

The [regression test](https://github.com/kixel-ai/rust2/blob/24bbd319285c4928e3df7a5dcc68ef703cb8a76d/vango/crates/vango/tests/build.rs#L1780) held a compiler open until an isolated link finished. The baseline stalled there. The experiment matched Cargo's test outcomes and restored every action with one job after a three-job cold build. We compared invocation keys only on a separate fixture. On a three-library chain with one isolated and two shared tests, we wiped Vango's target between runs and compared all eight fingerprint invocation keys and the complete launch table against the baseline. All matched. Removing transitive digests from the link key changed both link fingerprints. Comparing the experiment with its new base after merging main also matched.

## Cached linker ThinLTO on Linux ELF

[thinlto.sh](thinlto.sh) builds the pinned `moq-relay` offline after fetching
dependencies. Run one complete comparison on a Linux host with perf counters.

```bash
nix develop .#build-experiments --command quest gate bench/build/thinlto.sh --runs 1
```

Each arm starts with a clean source tree and an empty Cargo target. All use
moq's release profile (one codegen unit), an explicit native target to keep
host tools out of the experiment, and the same bundled `gcc-ld/ld.lld`.
`fat` keeps the shipped fat LTO setting. `rustc-thin` switches it to thin.
`lld-thin-cached` disables Cargo LTO and passes `-C linker-plugin-lto` to the
target crates. It starts with an empty 8 GiB cache. The cross-worktree build
reuses that cache with the same edited sources at a new path and a fresh target.

[edit.sh](edit.sh) inserts a unique marker into the corpus's `moq-net`
GOAWAY send path. [moq-relay.sh](moq-relay.sh) starts two relays over a Unix
socket and drains one. The runtime column measures startup through the new
marker, including process scheduling and session setup. A stale or missing
marker fails the run. A wrapper times exactly one relay link per build,
excluding the compiler driver. Only the plugin arm does LTO inside that
interval. CPU and instructions cover the whole Cargo process tree via
`perf stat`, including the link.

### Linux ARM64 result, 2026-12-20

One pass on `azure-arm` with 64 jobs, rustc 1.98.1, LLD 22.1.8 and moq
`142b03bd5c8360444750872223b03db04b106978` produced the following results.

| arm | build | wall (s) | CPU (s) | instructions | ld.lld (s) | stripped bytes | relay startup to marker (s) |
|---|---|---:|---:|---:|---:|---:|---:|
| fat | cold | 166.975 | 363.321 | 2203537234902 | 0.074 | 19937792 | - |
| fat | edit | 160.563 | 226.741 | 1426113447147 | 0.075 | 19938144 | 0.016654 |
| rustc-thin | cold | 96.003 | 382.589 | 2330767354003 | 0.097 | 21741288 | - |
| rustc-thin | edit | 92.533 | 251.098 | 1554787210463 | 0.090 | 21741320 | 0.015150 |
| lld-thin-cached | cold | 99.011 | 377.586 | 2288239125909 | 35.582 | 21514416 | - |
| lld-thin-cached | edit | 93.880 | 206.188 | 1253040396781 | 35.873 | 21514416 | 0.015942 |
| lld-thin-cached | cross-worktree | 63.819 | 263.075 | 1481826763909 | 0.301 | 21514416 | 0.016714 |

**Keep vango unchanged.** The cached edit used 18% less CPU than stock
ThinLTO but showed no clear wall-time win (93.9 vs 92.5 s). Both thin builds
beat fat on elapsed time in this sample. The cached binary was 7.9% larger
than fat. That leaves no case here for a vango implementation issue for
external ThinLTO workspaces or a change to moq's fat-derived profiles.
A single build per cell cannot resolve small timing differences.

The cache worked. An independent inotify trace of `llvmcache-*` opens and
renames showed 175 new objects cold, 166 opens and nine new objects after the
edit, then 175 opens and no new objects across worktrees. Even with those
166 hits, the edit spent 35.9 s in LLD, about as long as cold. Only the
identical-source rebuild reduced that to 0.3 s. On an identical action,
[vangod](../../vango/README.md) can already restore the whole executable.

With one codegen unit per crate, a single large miss can still dominate
the link. We did not time individual units or test other unit counts.
Another 58.0 s of the cached edit fell outside the linker entirely.

Five additional two-relay runs per edited binary, alternating forward and
reverse order, all printed the expected marker. Median startup-to-marker
latency in milliseconds (range) was 13.88 (13.78–14.92) for fat,
14.68 (14.53–17.24) for rustc-thin and 14.86 (13.82–16.48) for cached.
The ranges overlap. This exercise does not measure sustained throughput.

**Threading probe.** We linked four separate Rust bitcode objects (each
exporting one function, compiled with `-O -C linker-plugin-lto --emit=obj`)
with the same bundled LLD, `-shared --threads=1 --time-trace
--time-trace-granularity=0`. The trace showed one distinct thread ID for
`Run ThinLTO backend thread (in-process)` with `--thinlto-jobs=1` and four
with `--thinlto-jobs=4`. Set the ThinLTO job bound explicitly even when
limiting the linker's other threads.
