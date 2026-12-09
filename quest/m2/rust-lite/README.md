# [L] rust-lite: dev-erased primitives and zero-syn reflection

## Goal

Ship reusable `rust-lite` dev-mode building blocks in `rust2`—type-erased `BTreeMap`/`HashMap` collections, a zero-`syn` static `FieldDesc` reflection JSON codec, a `rustc_driver` crate-boundary monomorphization linter, and a `panic-abort` build benchmark variant—so `rust2-ffi` and `moq` cut dev/test monomorphization, LLVM codegen, and `serde_derive` CPU without changing release performance or forking `rustc`.

Non-goals: altering release-profile runtime performance (every erasure switches back to zero-cost `std` types in release) or adding config files to consumers.

## Plan

Decided 2026-12-09 (maintainer, `/quest-plan`): ✅ build shared `rust-lite` primitives and boundary linting in `rust2` (`m2`) for `rust2-ffi` and `moq`, while tracking `moq`'s adoption (`kio::spawn`, `usage-derive` replacement, `panic=abort`, boxed `pub async fn`) via upstream issues (`moq-dev/moq#11223`, `#11224`, `#11225`) (rejected: putting all primitives inside `kio` only; skipping shared `rust-lite` crates/lints).

Grounded in the 2026-12-09 `-Zdump-mono-stats` and retired-instruction spike:

- `moq-net` already boxes its transport (`transport/boxed.rs`), so remaining monomorphization CPU concentrates in four places:
  1. `panic=unwind` landing pads and tables (**-17.3%** workspace rebuild, **-21.4%** unit tests under `panic = "abort"`).
  2. N-way `BTreeMap`/`HashMap` instantiation (**29.1%** of `moq-net`'s LLVM IR; **383** `BTreeMap/Set` + **149** `HashMap/Set` sites in `rust2-ffi`; prototype cuts **-67.8%** at `opt=0` and **-83.3%** at `opt=1`).
  3. Unboxed `tokio::spawn` (**10.5%–16.5%** of `moq-tokio`/`moq-relay`; prototype cuts **-79.1%**, **-84.0%** w/ abort) and unboxed crate-boundary `pub async fn` RPITs (which also trigger `recursion_depth_exceeding_limit`).
  4. Generic `serde_derive` (**46.1%** of `moq-auth`'s LLVM IR; zero-`syn` static `FieldDesc` prototype cuts **-77.4%** warm unwind / **-79.3%** warm abort).
