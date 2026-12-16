# mir-vm: checked MIR execution for Vango

## Goal

Build a configless, zero-LLVM direct MIR VM (`driver/vm`) integrated into `vango test --mir` to cut agentic Rust edit-to-test-verdict CPU by 10 to 100x on pure/sync crates (`codec-fixture`, `kla` serial unit tests, `moq-net` pure modules) — and conditionally on deterministic single-threaded async crates (`moq-net --features async`, `moq.pro` async unit tests) if [async-shims](/quest/m2/mir-vm/async-shims.md) clears its post-overlay measurement gate — leaving final CI, release builds, and `unsafe`/FFI/multi-threaded suites to `vango`'s native `rustc` lane and stock Cargo.

## Plan

Settled with the maintainer on 2026-12-09 (`/quest-plan` in `rust2`):

- ✅ **Sibling epic plugging into `vango`:** place the MIR VM epic in `quest/m2/mir-vm/` (library and CLI crate `driver/vm`, `rust2-vm`), drop our duplicate warm-loop Cargo wrapper, and wire the VM directly into `vango`'s DAG scheduler ([graph-and-cache](/vango/README.md)) as `vango test --mir` (rejected: colliding with `#1554` inside `vango` before `#1554` merges; maintaining a separate `warm-cargo` wrapper independent of `vango`'s DAG; `m1` or `m3` placement; dropping).
- ✅ **Two-stage frontend:** ship Stage 1 on stock nightly `rustc_driver` plus flat bytecode VM first (proving multi-crate hub-edit and non-incremental wins with 100% rustc parity), then run a Stage 2 persistent frontend daemon spike gated on Stage 1's measurements to decide whether to break the ~0.21 to 0.25G cold `rustc` floor on small leaf crates (rejected: `rustc_driver` only with no persistent frontend follow-up; `ra_ap_*` persistent daemon from day one; running Stage 2 in parallel with Stage 1).
- ✅ **CLI contract:** Cargo-familiar subcommands with compact agent-first output by default (verdict, tier, source span, trap kind), optional `--json`, and zero config files (rejected: JSON-only CLI; exact libtest stdout parity).

Settled with the maintainer on 2026-12-09 in the post-`#1554` reconciliation `/quest-plan`:

- ✅ **Keep sibling epic layout after `#1554` merged:** retain `quest/m2/mir-vm/` as a sibling of [vango](/quest/m1/vango/README.md) (promoted to `quest/m1/vango/` on 2026-12-09) rather than moving it under `vango`, preserving existing cross-repo links and keeping nightly `rustc_private` decoupled from stock-`rustc` `vango` (rejected: moving `mir-vm` under `vango`).
- ✅ **Cache checked bytecode in Stage 1.** Keep content-addressed `.r2ir` caching in the [Vango integration](/vango/README.md#mir-library-tests) (rejected: a separate Stage 1.5 quest or deferring caching to the persistent frontend).

Settled with the maintainer on 2026-12-09 in the post-PR `#1554` to `#1559` consolidation `/quest-plan`:

- ✅ **Keep `mir-vm` free of native `.so` bridges and Cranelift JIT, gating deterministic single-threaded async shims on native measurements (amended 2026-12-12 and 2026-12-14):** keep `driver/vm`'s generational slot-arena free of native `.so` FFI bridges, real OS threads, and in-process `cranelift-jit` (leaving native I/O, FFI, and multi-threaded suites to native `vango test` / [vango's ELF splicer](/vango/README.md#splice-body-only-edits)); keep [async-shims](/quest/m2/mir-vm/async-shims.md) gated on `moq-net --features async` measurements from [native edit measurements](/bench/build/README.md#native-edit-to-verdict) and [affected-tests](/bench/build/README.md#affected-tests) before committing to maintaining a custom `kio`/`tokio::sync` runtime inside `driver/vm` (rejected: native `.so` FFI bridge; in-process `cranelift-jit`; `mir-vm`-based model checking duplicating `klaw`; building async shims ahead of native overlay/affected-test measurements).

Decided 2026-12-15 (maintainer, opt-in audit): `rust2-vm test` and `vango test --mir` run full Rust analysis before execution and report `tier=mir`. Refuse unsupported operations with a source span before any test runs. Native tests remain the default for Vango. [Workspace measurements](/bench/build/README.md#vango-workspace-runs) showed that checking first enables incremental reuse and avoids passing borrow-invalid programs.

See the [historical spike baseline](/bench/build/README.md#original-mir-vm-spike) for the frontend floor.

## Related

- [vango: Cargo replacement over stock rustc](/quest/m1/vango/README.md) - companion Cargo replacement and workspace DAG that this MIR VM plugs into
- [Spike persistent frontend daemon](/quest/m3/mir-vm-persistent-frontend.md) - Stage 2 persistent frontend spike deferred to `m3` pending post-`m1` `vango` and Stage 1 measurements
- [Build-speed benchmark](/bench/build/README.md) - shared corpus and harness where Stage 1 adds `mir-vm` variants
- [Relink without rebuilding](/quest/m3/relink.md) - upstream rustc/cargo early cutoff work
- [Waiting: a rustc fork](/quest/m4/fork.md) - fork ledger (`mir-vm` runs on stock nightly `rustc_driver` and adds no fork requirement)
- [moq-dev/moq#11228](https://github.com/moq-dev/moq/issues/11228) - downstream dogfooding on `moq-net` pure codec and route algebra tests
- [kixel-ai/quest#1717](https://github.com/kixel-ai/quest/issues/1717) - agent guidance for optional `vango test --mir` runs
