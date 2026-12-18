# [S] Measure default LLVM-O3 no_panic proof on moq-net, kuic, and rind decoders

## Goal

Re-run [rust2-pure](/nightly/driver/pure/README.md)'s default LLVM-O3 `no_panic` proof pass (without `--no-llvm-proof`) on the `moq-net`, `kuic`, and `rind` decoder crates, record the surviving traps and incomplete proofs in [nightly/driver/pure/README.md](/nightly/driver/pure/README.md#decoder-checks), and file a follow-up issue for caller-checked `rust_pure::requires` preconditions only if real helper-boundary traps survive LLVM-O3.

Non-goals: implementing `rust_pure::requires` or changing `proof.rs` before the default LLVM-O3 baseline is measured, or modifying `moq`/`rind` production code in this PR.

## Plan

Decided 2026-12-18 (maintainer, round-1 review of `/quest-plan`): ✅ measure the default LLVM-O3 proof pass on `moq-net`, `kuic`, and `rind` first before building precondition machinery, since the existing `Decoder checks` section in [nightly/driver/pure/README.md](/nightly/driver/pure/README.md#L203-L209) ran with `--allow-impure --no-llvm-proof` and included constant shifts and fuzz-harness assertions that LLVM-O3 may already fold (rejected: building `rust_pure::requires` ahead of measurement; dropping precondition investigation altogether).

Implementation guidance:
- Run `rust2-pure --allow-impure` (with the default LLVM-O3 proof enabled, excluding `_fuzz` harness assertions where they mask production decoder roots, and recording the exact commits and feature flags) on `moq-net`, `kuic`, and `rind`.
- Classify every surviving trap (`bounds`, `overflow`, `slice`, `div-by-zero`, `unwrap/expect`, `explicit-panic`, `alloc-capacity`, `other`) and `incomplete` cause, explicitly separating:
  1. real decoder helper-boundary invariants that LLVM-O3 cannot prove across calls (candidates for `rust_pure::requires`),
  2. genuine latent panic paths or arithmetic bugs in the decoders, and
  3. opaque/generic/indirect-call limitations of the LLVM proof pass.
- Update the `Decoder checks` section of [nightly/driver/pure/README.md](/nightly/driver/pure/README.md) with the measured LLVM-O3 results and reproducible commands.
- If real helper-boundary traps survive, file a follow-up issue for `rust_pure::requires` citing the concrete surviving call chains and noting the two architectural requirements already verified during planning:
  - [proof.rs](/nightly/driver/pure/src/proof.rs) currently spawns stock `rustc` with no query hooks, so lowering `requires` into callee `assume` + call-site trap requires running the `rust2-pure` driver with a MIR override during the proof compile;
  - keeping `pub` `no_panic` proofs closed requires rejecting `requires` callees reachable from generic, `#[inline]`, or `const` items (as well as `pub` roots and address-taken fn pointers) unless those call sites are verified in MIR.
