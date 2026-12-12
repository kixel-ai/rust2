# Post-v1 per-language FFI ergonomics

## Goal

Layer high-value ergonomic helpers on top of the minimal `std_ref` migration in [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md) across all six kept binding languages (TypeScript Rank-2 `ScopedRef` + `NoEscape` `with*` helpers, literal smart constructors, `std.tryRun` / `std.scoped` / `std.scopedAsync`, `std.match`, trait disambiguation; C++23 `rs::result` monadic combinators and `std::expected` interop; Swift 6.0+ sync concrete typed throws; Kotlin `inline`+`contract` `with*` helpers; Python two-step `Loan` context managers; Go `iter.Seq2` lazy iterators and `With*` helpers) without blocking `m1`'s `std_ref` migration or `remove-legacy-lender`.

Non-goals: changing `rust2-std`'s four-word `std_ref` ABI, blocking `moq`'s v1 binding switch, or enabling experimental compiler flags in consumers.

## Plan

Split from [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md) on 2026-12-12 (maintainer, `/quest-plan` in `rust2`): ✅ keep `m1/ffi-native-surfaces/` focused on the minimal `std_ref` migration, owned-handle parameter mechanism, and ABI-breaking surface floors needed to delete legacy `Lender` (`remove-legacy-lender.md`), and move additive 6-language ergonomics sugar plus lazy-iterator helpers into this `m2` epic (rejected: holding `m1` `std_ref` migration and `remove-legacy-lender` behind 6 languages' ergonomics sugar and `iterators.md`).

## Related

- [Per-language native surfaces (m1 core std_ref migration)](/quest/m1/ffi-native-surfaces/README.md) - minimal `std_ref` migration and owned-handle parameter surfaces this extends
- [Lazy iterators](/quest/m1/ffi-refs/iterators.md) - provides borrowing iterators wrapped by TS/Kotlin/Python/Go scoped and `iter.Seq2` helpers
- [Core Web Platform and TypeScript boundary ergonomics](/quest/m1/web/ts-platform-ergonomics.md) - companion `m1` Web Platform surface (`withSignal`, transferable `Uint8Array<ArrayBuffer>`, `Iterator.prototype`)
