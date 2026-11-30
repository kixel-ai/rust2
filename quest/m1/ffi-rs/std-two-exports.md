# [L] Prove std values cross between two exports in every language

## Goal

In each language, one process loads two exports from unrelated facades over the shared `std` package. A `std.Bytes` one returns crosses into the other without a copy and drops through its owner. The tests check this by address and drop count, and on the web by byte equality and the source's drop.

## Plan

- Two fixtures with distinct prefixes, each with a function taking and returning `Bytes` plus a drop counter. Load both libraries as cdylibs: two Rust static archives collide on Rust's own symbols ([multi-package report](/bench/ffi/multi-package.md#strategy-b-independent-c-abi-cdylibs)).
- Start with a C program, which needs no `std` package, then one test per language as each [std package](/quest/m1/ffi-rs/std-packages/README.md) lands.

Decided 2026-11-30 (maintainer, /quest-run):

- ✅ Name the runtime crate `rust2-std`, and name its binding packages and namespace after it (`@rust2/std`, `Rust2Std`, `std.Bytes`), keeping `rs.` only as a short alias where `std` clashes, such as C++'s `std` namespace (rejected: `rust2-code`; keep `rust2-rs`; rename the Rust crate only).

## Required

- [Per-language std packages](/quest/m1/ffi-rs/std-packages/README.md) - the shared types both exports use
