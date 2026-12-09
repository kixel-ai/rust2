# mir-vm: direct MIR VM and safe no-borrowck tier for vango

## Goal

Build a configless, zero-LLVM direct MIR VM (`driver/vm`) with a safe opt-in no-borrowck Tier 0 (`--yolo`) that plugs into `vango` (`vango test --yolo` and `vango test --mir`) to cut agentic Rust edit-to-test-verdict CPU by 10 to 100x on pure/sync crates and hub edits (`codec-fixture`, `kla` serial unit tests, `moq-net` pure modules), leaving final CI, release builds, and `unsafe`/FFI/threaded suites to `vango`'s native `rustc` lane and stock Cargo.

## Plan

Settled with the maintainer on 2026-12-09 (`/quest-plan` in `rust2`):

- ✅ **Sibling epic plugging into `vango` (`kixel-ai/rust2#1554`):** place the MIR VM epic in `quest/m2/mir-vm/` (library and CLI crate `driver/vm`, `rust2-vm`), drop our duplicate warm-loop Cargo wrapper, and wire the VM directly into `vango`'s DAG scheduler from [kixel-ai/rust2#1554](https://github.com/kixel-ai/rust2/pull/1554) as `vango test --yolo` and `vango test --mir` once `vango`'s `graph-and-cache` quest lands (rejected: colliding with `#1554` inside `quest/m2/vango/` before `#1554` merges; maintaining a separate `warm-cargo` wrapper independent of `vango`'s DAG; `m1` or `m3` placement; dropping).
- ✅ **Two-stage frontend:** ship Stage 1 on stock nightly `rustc_driver` plus flat bytecode VM first (proving multi-crate hub-edit and non-incremental wins with 100% rustc parity), then run a Stage 2 persistent frontend daemon spike gated on Stage 1's measurements to decide whether to break the ~0.21 to 0.25G cold `rustc` floor on small leaf crates (rejected: `rustc_driver` only with no persistent frontend follow-up; `ra_ap_*` persistent daemon from day one; running Stage 2 in parallel with Stage 1).
- ✅ **Explicit opt-in proof tiers:** Tier 0 (`--yolo`, opt-in lazy `after_expansion` + `mir_built` without borrowck, RPIT-aware fallback, clearly labeled `tier=yolo` in output) -> Tier 1 (`--mir`, full `typeck` + `mir_borrowck` + MIR VM) -> Tier 2 (native `vango test` / `cargo test` + `clippy`). Unsupported `unsafe`/FFI/inline-asm constructs are refused before execution with a source span during reachable-MIR validation, never silently falling back at runtime (rejected: hybrid native `.so` dylib fallback for `unsafe`/FFI deps; checked MIR only without Tier 0).
- ✅ **CLI contract:** Cargo-familiar subcommands with compact agent-first output by default (verdict, tier, source span, trap kind), optional `--json`, and zero config files (rejected: JSON-only CLI; exact libtest stdout parity).

Spike baseline (2026-12-09, `nightly-2026-11-12`, `perf stat -e instructions:u` + `user+sys` CPU, trimmed mean over 5 rounds after real body edits):

- On a temporary copy of `ts/fixtures/codec` with 8 added sync codec `#[test]` functions (2,816 LOC, including a 1,000-varint loop = 613k MIR steps): one-shot `yolo-lazy` direct used 17.8x fewer instructions than `cargo miri test` on all 8 tests (`0.845G` vs `15.040G`) and 15.5x fewer on 1 test (`0.317G` vs `4.914G`), 17.9x fewer than `rust2-ts` + Bun (`5.676G`) on 1 test, and 2.7x fewer instructions (`0.317G` vs `0.849G`) and 3.0x less CPU (`0.083s` vs `0.247s`) than incremental `cargo test` on 1 test.
- On `kla` (`kla/src/lib.rs` + `kla/src/liveness.rs`, 4,457 LOC, 32 unit tests, heavy generics): the `yolo-lazy` expand+HIR **frontend floor** (parse, expand, resolve, HIR only, with no MIR execution) measured `0.245G` instructions (`0.060s` CPU), vs full incremental `cargo test` (1 test) at `1.404G` (`0.400s` CPU; 5.7x instruction / 6.7x CPU headroom) and non-incremental `cargo test` at `10.418G` (`2.000s` CPU; 42.5x instruction / 33.3x CPU headroom). Skipping `mir_borrowck` alone saved 18.3% (`codec-fixture`) to 22.4% (`kla`) of full analysis.
- Zero native UB in Tier 0: generational slot epochs caught dangling stack/box refs (`DanglingRef`), move-state tracking caught `UseAfterMove`, and container mutation versions caught slice invalidation (`StaleSlice`).

## Related

- [kixel-ai/rust2#1554](https://github.com/kixel-ai/rust2/pull/1554) - companion `vango` (Cargo replacement over stock `rustc`) and `rust-lite` plan that this MIR VM plugs into
- [Build-speed benchmark](/bench/build/README.md) - shared corpus and harness where Stage 1 adds `mir-vm` variants
- [Run a changed moq function sooner](/quest/m2/warm-edit.md) - complementary m2 warm-edit benchmark targeting full `moq-relay` execution
- [Relink without rebuilding](/quest/m3/relink.md) - upstream rustc/cargo early cutoff work
- [Waiting: a rustc and cargo fork](/quest/m4/fork.md) - fork ledger (`mir-vm` runs on stock nightly `rustc_driver` and adds no fork requirement)
- [moq-dev/moq#11228](https://github.com/moq-dev/moq/issues/11228) - downstream dogfooding on `moq-net` pure codec and route algebra tests
- [kixel-ai/quest#1717](https://github.com/kixel-ai/quest/issues/1717) - optional Tier 0 `vango test --yolo` agent inner-loop guidance
