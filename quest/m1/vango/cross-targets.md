# [M] Cross-compiling with --target in vango

## Goal

`vango build`, `vango check`, and `vango test` take `--target <triple>` (and `[build] target`) as Cargo does: host units (build scripts, proc macros, and their dependencies) build for the host and everything else for the target, each with its own `rustc --print cfg`, rustflags, linker, and output directory, and the unit graph keeps matching Cargo's `--unit-graph` for the same command.

Non-goals: `-Z build-std`, or running cross-compiled tests through a `runner`.

## Plan

[PR #1619](https://github.com/kixel-ai/rust2/pull/1619) supports only host builds and refuses `CARGO_BUILD_TARGET`, while `rust2`'s own tests build `wasm32-wasip1` and `wasm32-unknown-unknown` crates and `moq` builds Android, iOS, and wasm targets.

- Carry a compile kind (host or a target triple) in each unit, as Cargo's `CompileKind` does, and stop merging host and target units when they differ (`unit.rs`'s `share` pass).
- Probe each kind's cfg and pass `--target` to rustc and `TARGET` to build scripts per kind.
- Extend `tests/graph.rs` with `--target` cases differential against Cargo.

## Related

- [Single-binary test linking](/quest/m1/vango/test-linking.md) - keeps per-target binaries on non-ELF and foreign targets
