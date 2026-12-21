# [S] Compile the C++ headers with GCC 13 again

## Goal

The generated C++ headers and `std.hpp` compile and pass their package checks with Ubuntu 24.04's GCC 13.3 on x86_64 and aarch64, with the same API as on newer compilers.

## Plan

[#2089](https://github.com/kixel-ai/rust2/pull/2089) gave `rs::result` explicit object parameters (`this auto &&self`, `ffi/c/runtime/std.hpp:1027`), which GCC supports from 14. All four [C package jobs](https://github.com/kixel-ai/rust2/actions/runs/50835384612/job/156917392201) have failed since with `expected identifier before 'this'`.

Decided 2026-12-21 (maintainer, `/quest-plan`): ✅ keep GCC 13 as the floor and check it in the merge queue (rejected: requiring GCC 14, which drops Ubuntu 24.04's default compiler for no speed: five of these members written both ways compile to identical assembly on GCC 14, GCC 16 and Clang 21; checking GCC 13 only nightly).

- Write those members as ref-qualified overloads, keeping every value category and `constexpr`/`requires` the current ones have.
- Check the rest of `std.hpp` and the generated headers for other C++23 features GCC 13 lacks.
- Compile the api fixture's C++ with GCC 13 in the merge queue, so the next such use fails before it lands. State the floor (GCC 13) where `ffi/README.md` requires C++23.

## Hosts

- linux - Ubuntu's GCC 13
