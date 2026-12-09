# mir-vm: direct MIR VM and safe no-borrowck tier for vango

## Goal

Build a configless, zero-LLVM direct MIR VM (`driver/vm`) with a safe opt-in no-borrowck Tier 0 (`--yolo`) that plugs into `vango` (`vango test --yolo` and `vango test --mir`) to cut agentic Rust edit-to-test-verdict CPU by 10 to 100x on pure/sync crates and hub edits (`codec-fixture`, `kla` serial unit tests, `moq-net` pure modules), leaving final CI, release builds, and `unsafe`/FFI/threaded suites to `vango`'s native `rustc` lane and stock Cargo.

## Plan

Settled with the maintainer on 2026-12-09 (`/quest-plan` in `rust2`):

- ✅ **Sibling epic plugging into `vango`:** keep the MIR VM epic in `quest/m2/mir-vm/` (library and CLI crate `driver/vm`, `rust2-vm`) as a sibling of [vango](/quest/m2/vango/README.md) rather than merging it under `quest/m2/vango/`, drop the duplicate warm-loop Cargo wrapper, and wire the VM directly into `vango`'s DAG scheduler ([graph-and-cache](/quest/m2/vango/graph-and-cache.md)) as `vango test --yolo` and `vango test --mir` (rejected: moving `mir-vm` under `quest/m2/vango/`; maintaining a separate `warm-cargo` wrapper independent of `vango`'s DAG; `m1` or `m3` placement; dropping).
- ✅ **Two-stage frontend:** ship Stage 1 on stock nightly `rustc_driver` plus flat bytecode VM first (proving multi-crate hub-edit and non-incremental wins with 100% rustc parity), then run a Stage 2 persistent frontend daemon spike gated on Stage 1's measurements to decide whether to break the ~0.21 to 0.25G cold `rustc` floor on small leaf crates (rejected: `rustc_driver` only with no persistent frontend follow-up; `ra_ap_*` persistent daemon from day one; running Stage 2 in parallel with Stage 1).
- ✅ **Explicit opt-in proof tiers with monotonic Stage 1 reuse:** Tier 0 (`--yolo`, opt-in lazy `after_expansion` + `mir_built` without borrowck, RPIT-aware fallback, clearly labeled `tier=yolo` in output) -> Tier 1 (`--mir`, full `typeck` + `mir_borrowck` + MIR VM) -> Tier 2 (native `vango test` / `cargo test` + `clippy`). Fold monotonic in-process Tier 0 -> Tier 2 `TyCtxt` reuse (`--yolo --prove`, running `mir_borrowck` on the same warm `TyCtxt` with zero frontend recomputation) and content-addressed `.r2ir` flat-bytecode caching into Stage 1 (`vm-core.md`, `bytecode-and-std.md`, `vango-integration.md`) (rejected: separate Stage 1.5 quest; deferring both to `persistent-frontend.md`; hybrid native `.so` dylib fallback for `unsafe`/FFI deps; checked MIR only without Tier 0).
- ✅ **CLI contract:** Cargo-familiar subcommands with compact agent-first output by default (verdict, tier, source span, trap kind), optional `--json`, and zero config files (rejected: JSON-only CLI; exact libtest stdout parity).

Spike baseline (2026-12-09, `nightly-2026-11-12`, `perf stat -e instructions:u` + `user+sys` CPU):

- On a temporary copy of `ts/fixtures/codec` with 8 added sync codec `#[test]` functions (2,816 LOC, including a 1,000-varint loop = 613k MIR steps, trimmed mean over 5 rounds): one-shot `yolo-lazy` direct used 17.8x fewer instructions than `cargo miri test` on all 8 tests (`0.845G` vs `15.040G`) and 15.5x fewer on 1 test (`0.317G` vs `4.914G`), 17.9x fewer than `rust2-ts` + Bun (`5.676G`) on 1 test, and 2.7x fewer instructions (`0.317G` vs `0.849G`) and 3.0x less CPU (`0.083s` vs `0.247s`) than incremental `cargo test` on 1 test.
- On `kla` (`kla/src/lib.rs` + `kla/src/liveness.rs`, 4,457 LOC, 32 unit tests, heavy generics): the `yolo-lazy` expand+HIR **frontend floor** (parse, expand, resolve, HIR only, with no MIR execution) measured `0.245G` instructions (`0.060s` CPU), vs full incremental `cargo test` (1 test) at `1.404G` (`0.400s` CPU; 5.7x instruction / 6.7x CPU headroom) and non-incremental `cargo test` at `10.418G` (`2.000s` CPU; 42.5x instruction / 33.3x CPU headroom). Skipping `mir_borrowck` alone saved 18.3% (`codec-fixture`) to 22.4% (`kla`) of full analysis.
- On `moq-net` (deps pre-warmed, `CARGO_INCREMENTAL=0`, `r2tier` spike): on `--no-default-features` (6,863 bodies), Tier 0 (`expand + typeck + mir_built`, no borrowck/LLVM) took `1.82s` CPU (`2.00s` including serializing a `9.38 MB` `.r2ir` in `21.1 ms`), and monotonic in-process Tier 0 -> Tier 2 (`+ mir_borrowck` on the same `TyCtxt`) took `2.86s` CPU (**-43%** vs separate Tier 0 + `check` at `5.02s`). On `--features async` (9,999 bodies), Tier 0 took `3.41s` vs `8.26s` stock `rustc` check, and monotonic Tier 0 -> Tier 2 took `6.99s` (**-44%** vs separate `12.58s`). On a 6-test poll-first state-machine and varint fixture (`poll_bench`, 101k MIR steps), cached `.r2ir` -> VM ran in `0.006s` / `0.035G` (21.2x less CPU than warm `cargo test`) and fused Tier 0+1 ran in `0.023s` / `0.095G` (5.5x less CPU than warm `cargo test`).
- Zero native UB in Tier 0: generational slot epochs caught dangling stack/box refs (`DanglingRef`), move-state tracking caught `UseAfterMove`, and container mutation versions caught slice invalidation (`StaleSlice`).

## Related

- [vango: Cargo replacement over stock rustc](/quest/m2/vango/README.md) - companion Cargo replacement and workspace DAG that this MIR VM plugs into
- [Build-speed benchmark](/bench/build/README.md) - shared corpus and harness where Stage 1 adds `mir-vm` variants
- [Run a changed moq function sooner](/quest/m2/warm-edit.md) - complementary m2 warm-edit benchmark targeting full `moq-relay` execution
- [Relink without rebuilding](/quest/m3/relink.md) - upstream rustc/cargo early cutoff work
- [Waiting: a rustc fork](/quest/m4/fork.md) - fork ledger (`mir-vm` runs on stock nightly `rustc_driver` and adds no fork requirement)
- [moq-dev/moq#11228](https://github.com/moq-dev/moq/issues/11228) - downstream dogfooding on `moq-net` pure codec and route algebra tests
- [kixel-ai/quest#1717](https://github.com/kixel-ai/quest/issues/1717) - optional Tier 0 `vango test --yolo` agent inner-loop guidance
