# mir-vm: direct MIR VM and safe no-borrowck tier for vango

## Goal

Build a configless, zero-LLVM direct MIR VM (`driver/vm`) with a safe no-borrowck Tier 0 (`--yolo`) that plugs into `vango` (`vango test --yolo` and `vango test --mir`) to cut agentic Rust edit-to-test-verdict CPU by 10 to 100x on pure/sync crates and hub edits (`codec-fixture`, `kla`, `moq-net` pure modules), leaving final CI, release builds, and `unsafe`/FFI suites to `vango`'s native `rustc` lane and stock Cargo.

## Plan

Settled with the maintainer on 2026-12-09 (`/quest-plan` in `rust2`):

- ✅ **Sibling epic plugging into `vango` (`kixel-ai/rust2#1554`):** place the MIR VM epic in `quest/m2/mir-vm/` (top-level library and CLI crate `driver/vm`, `rust2-vm`), drop our duplicate warm-loop Cargo wrapper, and wire the VM directly into `vango`'s DAG scheduler from [kixel-ai/rust2#1554](https://github.com/kixel-ai/rust2/pull/1554) as `vango test --yolo` and `vango test --mir` once `vango`'s `graph-and-cache` quest lands (rejected: colliding with `#1554` inside `quest/m2/vango/` before `#1554` merges; maintaining a separate `warm-cargo` wrapper independent of `vango`'s DAG; `m1` or `m3` placement; dropping).
- ✅ **Two-stage frontend:** ship Stage 1 on stock nightly `rustc_driver` plus flat bytecode VM first (proving multi-crate hub-edit and non-incremental wins with 100% rustc parity), then run a Stage 2 persistent frontend daemon spike gated on Stage 1's measurements to decide whether to break the ~0.21 to 0.25G cold `rustc` floor on small leaf crates (rejected: `rustc_driver` only with no persistent frontend follow-up; `ra_ap_*` persistent daemon from day one; running Stage 2 in parallel with Stage 1).
- ✅ **Explicit opt-in proof tiers:** Tier 0 (`--yolo`, lazy `after_expansion` + `mir_built` without borrowck, RPIT-aware fallback) -> Tier 1 (`--mir`, full `typeck` + `mir_borrowck` + MIR VM) -> Tier 2 (native `vango test` / `cargo test` + `clippy`). Unsupported `unsafe`/FFI constructs fail loud with a source span, never silently falling back at runtime (rejected: hybrid native `.so` dylib fallback for `unsafe`/FFI deps; checked MIR only without Tier 0).
- ✅ **CLI contract:** Cargo-familiar subcommands with compact agent-first output by default (verdict, source span, trap kind), optional `--json`, and zero config files (rejected: JSON-only CLI; exact libtest stdout parity).

Spike baseline (2026-12-09, `nightly-2026-11-12`, `perf stat -e instructions:u` + `user+sys` CPU, trimmed mean over 5 rounds after real body edits):

- On `codec-fixture` (2,816 LOC, 8 tests incl. 1,000-varint loop = 613k MIR steps): one-shot `yolo-lazy` direct beat `cargo miri test` by 17.8x on all 8 tests (`0.845G` vs `15.040G`) and 15.5x on 1 test (`0.317G` vs `4.914G`), beat `rust2-ts` + Bun (`5.676G`) by 17.9x on 1 test, and beat incremental `cargo test` (`0.849G`) by 2.7x on 1 test (`0.083s` vs `0.247s` CPU).
- On `kla` (4,457 LOC, 33 tests, heavy generics): `yolo-lazy` expand+HIR floor (`0.245G`, `0.060s` CPU) beat incremental `cargo test` (`1.404G`, `0.400s` CPU) by 5.7x instructions (6.7x CPU) and non-incremental `cargo test` (`10.418G`, `2.000s` CPU) by 42.5x instructions (33.3x CPU); skipping `mir_borrowck` alone saved 18.3% (`codec-fixture`) to 22.4% (`kla`) of full analysis.
- Zero native UB in Tier 0: generational slot epochs caught dangling stack/box refs (`DanglingRef`), move-state tracking caught `UseAfterMove` and provided exact dynamic `Drop` on `mir_built`, and container mutation versions caught slice invalidation (`StaleSlice`).

## Related

- [kixel-ai/rust2#1554](https://github.com/kixel-ai/rust2/pull/1554) - companion `vango` (Cargo replacement over stock `rustc`) and `rust-lite` plan that this MIR VM plugs into
- [Run a changed moq function sooner](/quest/m2/warm-edit.md) - complementary m2 warm-edit benchmark targeting full `moq-relay` execution
- [Relink without rebuilding](/quest/m3/relink.md) - upstream rustc/cargo early cutoff work
- [Waiting: a rustc and cargo fork](/quest/m4/fork.md) - fork ledger (`mir-vm` runs on stock nightly `rustc_driver` and adds no fork requirement)
- [moq-dev/moq#11228](https://github.com/moq-dev/moq/issues/11228) - downstream dogfooding on `moq-net` pure codec and route algebra tests
- [kixel-ai/quest#1717](https://github.com/kixel-ai/quest/issues/1717) - optional Tier 0 `vango test --yolo` agent inner-loop guidance
