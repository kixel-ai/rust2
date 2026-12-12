# [L] Token-stream proc-macro expansion cache in vango

## Goal

On a cold build for a host triple, `vango` skips compiling proc-macro crates and the `syn`/`quote`/`proc-macro2` subtree under them by replaying cached expansions, with outputs byte-identical to a build that ran the macros.

## Plan

Decided on 2026-12-12 by the maintainer: rescoped from an L implementation to an S/M spike, which [PR #1678](https://github.com/kixel-ai/rust2/pull/1678) ran ([evidence](/bench/build/README.md#proc-macro-subtree)). On `moq-relay` the subtree is 19.2% of a clean build (132.9G instructions). The remote cache already elides it for hosts of the same triple, and keying links by the resolved linker's content rather than `PATH` (also #1678) made a peer with another `PATH` restore it too. What is left is the cold build on each other triple after a change to the subtree: about 68 CPU-s per triple over the six months to 2026-12-12, or about 136 CPU-s across the fleet's three triples. Portable [WASM proc macros](/quest/m2/vango-wasm-proc-macros.md) would remove the same cost with exact semantics and no new cache format.

If built, settle these first:

- **Substitution**: how a cached expansion reaches stock `rustc`, which `vango` runs unmodified (a stub proc-macro dylib replaying recorded output and spans, a `rustc_private` driver that only nightly toolchains get, or source rewriting, which loses hygiene and cannot resolve `#[derive]` before name resolution), and which toolchains it serves, given `moq` builds on stable.
- **Invariant**: a consumer's `.rlib` and `.rmeta` are byte-identical to a build that ran the macro, proven by a differential test over the corpus.
- **Keys**: each consumer's key names the proc macro's `.so` digest today (`exec.rs` `compile`), so an elided build would share no result with a normal one; key consumers on a digest both builds compute.
- **Misses**: `schedule` runs a fixed DAG; a miss partway through a consumer has to build the macro's closure late and rerun the consumer.
- **Attribute macros**: `tokio-macros` and `tracing-attributes` take whole function bodies as input, so excluding them keeps `syn` in the graph.

## Waiting

- Maintainer: Build a token-stream proc-macro expansion cache in `vango`? Measured on moq-relay (bench/build/README.md, "Proc-macro subtree"), it could save about 136 CPU-s of cold cross-triple compiles every six months across the fleet, and needs a substitution mechanism into stock rustc, byte-identical outputs, reformulated consumer keys, and a late-build miss path.
  - Drop it (Recommended) - the saving is under one cold moq-relay build per six months; delete this quest and leave the cross-triple case to WASM proc macros
  - Build it - take on the five design decisions in the plan for about 136 CPU-s every six months

## Related

- [WASM proc macros](/quest/m2/vango-wasm-proc-macros.md) - removes the same cross-triple cost portably
