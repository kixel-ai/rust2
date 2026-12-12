# Translate moq-net's model to TypeScript

## Goal

[rust2-ts](/ts/README.md) translates `moq-net`'s model layer (with `kio`) and compares its
generated `pub` API against `rust2-wasm` on `bench/ffi`'s model cases without degrading
native Rust hot-path performance in `kio::log` or `moq_net::model::frame::Segment`.

## Plan

Decided 2026-12-11 (maintainer, /quest-run): replan requested; the 2026-12-07 backend
and 2026-12-10 wait assumed moq would ship safe single-threaded wasm32 implementations.
Moq [declined them on December 8](https://github.com/moq-dev/moq/issues/11103) because it
has no wasm32 CI. [Its backlog decision](https://github.com/moq-dev/moq/pull/11091)
leaves this experiment in rust2.

✅ Keep the independent model pin and the comparison in m3. The December 10 decision
removed the WASM gate prerequisite. Neither project waits for the other. The
[DOM benchmark](/quest/m2/wasm/dom-boundary-bench.md) guides the crate split.
`rust2-wasm` remains the shipping route for whole `moq-net`. As agreed November 9,
moq considers replacing it only where the translation measures faster or smaller.

**Agent proposal.** Translate the unmodified model and reachable kio code from MIR.
Rust2 owns the fixture, host clock, task support, codec and two storage mappings,
their differential tests and pin updates. Zero refusals covers every model root
and everything it reaches, including compressed tracks. Whole-crate censuses of
`moq-net` and `kio` remain separate diagnostics. No consumer bindings, source edits,
feature switches, target twins or runtime WASM fallback.

Reopen December 7's rejection of moq-specific mappings for just the log and private
frame storage. Extend [stock lowering](/ts/src/lower/stock.rs) to recognize the
reviewed dependency sources by digest, resolved definitions and signatures before descending
into pointer-bearing fields, methods or drop glue. Check the pinned implementation
and its callers' invariants on updates. Reject drift, lookalikes and unmapped uses
at their Rust spans. Keep the [unsafe policy](/quest/m3/README.md) for all other
code, including address casts, pointer arithmetic and dereferences, unions and
explicit allocation. Native builds retain the Verus-proved log and raw segment.

## Waiting

- Maintainer: Moq declined wasm32 twins. How should rust2 implement the log and private frame segment for stock model translation?
  - Built-in TypeScript mappings (Recommended) - Reuse the existing stock lowering and byte owners. Rust2 must track private frame changes at each pin.
  - Compiler-supplied safe Rust implementations - Type-check and translate replacement bodies for the same verified items. This keeps their logic in Rust but needs a new way to substitute types and bodies across crates.

## Related

- [rust2-wasm](/quest/m2/wasm/README.md) - browser delivery and crate-split measurements
