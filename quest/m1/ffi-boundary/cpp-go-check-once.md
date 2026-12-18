# [M] Complete check-once Rust-type wrappers in C++23 and Go before moq v1

## Goal

Close the remaining check-once Rust-type wrapper gaps in `rust2-cpp` (`rs::str`, `rs::path`, `rs::non_zero<T>` for all integer widths, `rs::scalar`, and `rs::duration`) and `rust2-go` (`[N]T` for `[T; N]` and check-once `std.Path`) so invalid values fail once at conversion rather than aborting in Rust or re-checking on every call, with updated `ffi/{cpp,go}/surface/` snapshots, `--baseline` break detection, and differential tests before `moq` locks v1.

Non-goals: changing Swift, Kotlin, Python, or TypeScript check-once wrappers (already landed), dropping `-fno-exceptions -fno-rtti` support in C++, or emitting unchecked-UTF-8 C symbols for public C ABI callers.

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` in `rust2`):
- ✅ **Full check-once wrapper parity in C++ and Go before `moq` v1:** add C++ check-once wrappers (`rs::str`, `rs::path`, `rs::non_zero<T>`, `rs::scalar`, `rs::duration`) and fix Go (`[N]T` for `[T; N]`, `std.Path`) to match `AGENTS.md`'s check-once invariant across all bindings (rejected: partial parity leaving raw C++ strings/paths and Go string paths; leaving C++ and Go unchanged).

Implementation:
- **C++23 (`ffi/cpp/src/lib.rs`, `ffi/c/runtime/std.hpp`):**
  - Add check-once value wrappers in `std.hpp` preserving `-fno-exceptions -fno-rtti` via fallible `try_from(...) -> std::optional<T>` factories plus C++23 `consteval` constructors for compile-time literals:
    - `rs::non_zero<T>` covering all signed/unsigned integer widths (`uint8_t..size_t`, `int8_t..ptrdiff_t`, plus existing 128-bit forms), replacing raw integers in `ffi/cpp/src/lib.rs:335`.
    - `rs::scalar` validating Unicode scalar values (`0..=0x10FFFF` excluding surrogates `0xD800..=0xDFFF`), replacing raw `char32_t` (`ffi/cpp/src/lib.rs:338`).
    - `rs::duration` enforcing `nanos < 1_000_000_000` with checked accessors, replacing raw `::std_duration` (`ffi/c/runtime/std.hpp:76`).
    - `rs::str` validating UTF-8 once at construction and `rs::path` validating OS/Windows WTF-8 once at construction, replacing raw unvalidated `rs::buf`/`rs::input` on string and path parameters (`ffi/cpp/src/lib.rs:339-341`).
    - Migrate `rs::static_str` from aborting on invalid UTF-8 to `try_from` for dynamic input, a C++23 `consteval` constructor for literals, and infallible `static_str(const rs::str &)` for checked text.
  - Keep `from_utf8` and scalar range checks on public C ABI entry points so arbitrary C callers remain memory-safe.
- **Go (`ffi/go/src/lib.rs`, `ffi/go/runtime/ffi_cgo.go`, `ffi/runtime/go/std/`):**
  - Map `[T; N]` to fixed-length Go arrays `[N]T` instead of `[]T`, deleting per-call `fixed_` length checks (`ffi/go/runtime/ffi_cgo.go:417-422`, `ffi/go/src/lib.rs:1374-1377`).
  - Add check-once `std.Path` (with `std.PathOf(s string) (std.Path, error)` validating Windows WTF-8 once at construction and infallibly passing on Unix) so calls taking `&Path`/`PathBuf` stop running `checkPath_` (`ffi/go/runtime/ffi_cgo.go:285-305`) and stop adding spurious `error` returns where Rust is infallible.
- **Baseline lock & verification:**
  - Bump `abi::RULES` and extend `lock.rs::breaks` so pre-change baselines report breaks on affected C++ and Go signatures (as rules 6 does for interned inputs).
  - Update `ffi/README.md`, `ffi/{cpp,go}/surface/`, and differential/compile-fail tests in C++ (GCC, Clang, MSVC, including `-fno-exceptions -fno-rtti`) and Go proving invalid inputs fail at wrapper construction and valid wrappers round-trip losslessly.

## Required

- [C++23 floor, Ref/RefMut, and implicit owned-handle borrows](/quest/m1/ffi-native-surfaces/cpp23.md) - lands the C++23 floor and `std_ref` migration in `rust2-cpp` before adding C++23 `consteval` check-once wrappers
- [Go core concrete Ref/RefMut](/quest/m1/ffi-native-surfaces/go.md) - lands the `std_ref` migration in `rust2-go` before updating Go's `[T; N]` and `Path` surfaces
