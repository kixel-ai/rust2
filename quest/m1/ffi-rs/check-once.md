# [M] Check each binding's values once, at conversion into a runtime type

## Goal

Every binding checks a value Rust cannot hold once, where it converts into the runtime's
type, as [AGENTS.md](/AGENTS.md) requires, rather than in each call it passes through: text,
`char`, and `NonZero<T>` in TypeScript (web and Node).

Go, Python, and Kotlin check text, `char`, and `NonZero` as they are made: Go's `std.Str`,
`std.Scalar`, and `std.NonZero[T]` are structs made by checking constructors, Python's
`Str`, `Scalar`, and `NonZero` subclasses of `str` and `int` checked in `__new__`, and
Kotlin's `rust2.std.Str` a class holding its UTF-8 and `Scalar`, `NonZeroU8` and the rest
value classes checked in their constructors, which also wrap `usize`, `isize`, and `u128` as
`USize`, `ISize`, and `U128`. A failed check throws the language's own error
(Kotlin's `rust2.std.InvalidValueException`). CPython's and JNI's glue pass a `Str`'s UTF-8
to Rust as a `Buf::text` view, which `rust2-std` reads as text unchecked. The C ABI glue,
Go's included, still checks the UTF-8 of each string a call takes, since any C caller
reaches it, and TypeScript's calls go through it.

## Plan

Decided 2026-12-07 (maintainer, `/quest-run`): this quest starts without waiting on the std packages' first registry publishes, as for ffi-refs/references, since only those publishes remain there (rejected: keeping the std-packages epic as a blocker).

The [rs.* spike](/bench/ffi/rs.md#check-once-audit) audited each binding: Swift and C# hold
the rule already, the other managed bindings check text, `char`, and `NonZero` in every
call, Go returns an `error` from every call taking text for it alone, and the glue's
`from_utf8` checks every string in every binding.

Decided 2026-11-29 (maintainer, [kixel-ai/rust2#1121](https://github.com/kixel-ai/rust2/pull/1121) pick):

- `rs.Str`, the text's UTF-8 held by the runtime, crosses where the language's string can
  hold what Rust's cannot (Kotlin, Python, Go, Dart, TypeScript), as C#'s `Str` does, with
  conversions to and from the native string that fail there; a call taking one copies and
  checks nothing. Text-taking calls in Kotlin, Python, Go, Dart, and TypeScript accept
  `rs.Str` only (rejected: also accept the native string and check/encode in the call).
- `NonZero<T>` and `char` cross as zero-cost checked wrappers where the language has them:
  a Kotlin value class, a Dart extension type, a Go named struct, and TypeScript and Python
  types checked at construction.
- A lossless scalar stays the language's own type, as an alias (`rs.Bool`, `rs.U32`) (amended 2026-12-10 below: no extra `std.Bool`/`std.U32` aliases required, matching Go, Python, and Kotlin already landed on `main`).
- Amend [AGENTS.md](/AGENTS.md) so dynamically typed bindings (Python, TypeScript, Dart)
  check narrower integer scalars at the call rather than wrapping every integer (rejected:
  wrap every narrower integer in Python, TypeScript, and Dart).

Decided 2026-11-30 (maintainer, /quest-run):

- ✅ Name the runtime crate `rust2-std`, and name its binding packages and namespace after it (`@rust2/std`, `Rust2Std`, `std.Bytes`), so this quest's `rs.*` types are `std.*`, keeping `rs.` only as a short alias where `std` clashes, such as C++'s `std` namespace (rejected: `rust2-code`; keep `rust2-rs`; rename the Rust crate only).

Decided 2026-12-07 (maintainer, [kixel-ai/rust2#1518](https://github.com/kixel-ai/rust2/pull/1518)):

- ✅ Split the quest per binding: Go and Python landed in that PR, and this quest keeps Kotlin (with its `USize`/`ISize`/`U128` wrappers and JNI's `Buf::text`), Dart, and TypeScript (web, Node, and React Native, whose JSI glue converts strings in C++, so it needs its own design choice) (rejected: finish all five bindings in one PR). Kotlin landed in [kixel-ai/rust2#1528](https://github.com/kixel-ai/rust2/pull/1528).
- ✅ Keep the UTF-8 check in the shared C ABI glue, which every C caller reaches and a binding's unchecked constructor relies on: Dart, TypeScript web and Node, and React Native keep it, and only a binding-private entry point (CPython's, and JNI's here) passes `Buf::text` and skips it (rejected: trusted private entry points for every binding).

React Native's JSI glue now encodes each string's UTF-16 to UTF-8 in C++ (`utf8` in
`ffi/runtime/rt.jsi.hpp`), throwing on a lone surrogate. With `std.Str` holding its UTF-8,
the glue reads a `Str`'s bytes as an `ArrayBuffer` view and passes them to the checked C ABI,
moving encoding and lone-surrogate checking into `Str`'s constructor so the glue converts nothing.

Amended 2026-12-10 (maintainer, `/quest-plan` backlog and portfolio audits):
- ✅ Drop the 2026-11-29 `std.Bool`/`std.U32` primitive alias requirement (matching Go, Python, and Kotlin already landed on `main`).
- ✅ For TypeScript on unreleased ABI 2 (`0.2.0`), break `std.char` in place to accept a single Unicode scalar string (matching [ffi-native-surfaces/ts.md](/quest/m1/ffi-native-surfaces/ts.md)), rather than keeping ABI-1 numeric `std.char(number)` beside `std.charFrom`.
- ✅ Scope the remaining work to TypeScript (web and Node) only after Dart and React Native were cut in [delete-unused-ffi-targets](/quest/m0/delete-unused-ffi-targets.md).
