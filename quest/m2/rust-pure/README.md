# rust2-pure: panic lints on a sound engine

## Goal

A crate can write `deny(rust_pure::panic)` on itself, an item or an expression and trust that the denied code cannot panic, using the same engine that proves the bindings' facts.

Non-goals: SMT solvers over MIR, preconditions and inferred invariants ([#2076](https://github.com/kixel-ai/rust2/issues/2076), [#2097](https://github.com/kixel-ai/rust2/issues/2097)), and a proc-macro attribute crate.

## Plan

Still in force from 2026-12-18 (maintainer): stable crates write each attribute as `#[cfg_attr(rust_pure, ...)]`, since stable rustc rejects unregistered tool attributes, and reasons live in the source rather than in a lockfile.

Decided 2026-12-21 (maintainer, `/quest-plan`):
- ✅ `deny(rust_pure::panic)` covers everything the denied code calls and reports at the nearest line the crate owns (rejected: only the code as written, as `deny(unsafe_code)` does, which clippy mostly covers; keeping both rules).
- ✅ Each kind of panic is its own lint in the `panic` group, including `capacity` for a growing `Vec` or `String`, which a wasm32 buffer past 1 GiB can reach (rejected: leaving `capacity` out of the group).
