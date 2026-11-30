# [S] Check each library's std ABI once at load in every binding

## Goal

Every binding calls `<prefix>_std_abi()` once as it loads its library and fails loudly on a mismatch, in the language's own error, before any other call, as it checks `<prefix>_contract()` today. The number it compares against is the `rust2_std::ABI` the binding was generated with, and later the one its `std` package declares.

## Plan

- The C function and `rust2_std::ABI` exist (`ffi/runtime/std/lib.rs`). Add the check beside each binding's contract check: C and C++ (a `<PREFIX>_STD_ABI` macro), Kotlin, Python, Swift, Go, Dart, C#, the web, Node, and React Native.
- Test it by building one binding against a library whose ABI differs, as the contract check's tests do.

Decided 2026-11-30 (maintainer, /quest-run):

- ✅ Name the runtime crate `rust2-std`, and name its binding packages and namespace after it (`@rust2/std`, `Rust2Std`, `std.Bytes`), keeping `rs.` only as a short alias where `std` clashes, such as C++'s `std` namespace (rejected: `rust2-code`; keep `rust2-rs`; rename the Rust crate only).
