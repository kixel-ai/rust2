# [L] Token-stream proc-macro expansion cache in vango

## Goal

On a cold build for a host triple, `vango` skips compiling proc-macro crates and the `syn`/`quote`/`proc-macro2` subtree under them by replaying cached expansions, with outputs byte-identical to a build that ran the macros.

## Plan

Decided on 2026-12-12 by the maintainer, on the pre-start advisor's critique: rescoped from an L implementation to an S/M spike, which [PR #1678](https://github.com/kixel-ai/rust2/pull/1678) ran ([evidence](/bench/build/README.md#proc-macro-subtree)), leaving the build or drop decision below. On `moq-relay` the subtree is 19.2% of a clean build (132.9G instructions). The remote cache already elides it for hosts of the same triple with matching toolchain and Cargo home paths, and keying links by the resolved linker's content rather than `PATH` (also #1678) made a peer with another `PATH` restore it too. What is left is the cold build on each other triple after a change to the subtree: at most about 355 CPU-s per triple over the six months to 2026-12-12, or about 710 CPU-s across the fleet's three triples, for moq-relay. [WASM proc macros](/quest/m2/vango-wasm-proc-macros.md) would remove the same cost with exact semantics and no new cache format.

## Waiting

- Maintainer: Build a token-stream proc-macro expansion cache in `vango`? Measured on moq-relay (bench/build/README.md, "Proc-macro subtree"), it could save at most about 710 CPU-s of cold cross-triple compiles every six months across the fleet, five cold moq-relay builds. Building it first needs a design for: how a cached expansion reaches stock rustc (stub proc-macro dylib, nightly-only `rustc_private` driver, or source rewriting); byte-identical `.rlib`/`.rmeta` against a build that ran the macro, proven differentially; an expansion key naming the exact macro, its crate's dependency closure, and target cfg, with only deterministic macros allowed (none reading env or files); consumer keys that stop naming the macro's `.so` digest; a miss path in vango's fixed-DAG scheduler; and attribute macros such as `tokio-macros`, which keep `syn` in the graph if excluded.
  - Drop it (Recommended) - the saving is about five cold moq-relay builds per six months, and WASM proc macros remove the same cost without a new cache format; delete this quest
  - Build it - take on that design for about 710 CPU-s every six months

## Related

- [WASM proc macros](/quest/m2/vango-wasm-proc-macros.md) - removes the same cross-triple cost portably
