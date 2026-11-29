# [L] Check each binding's values once, at conversion into a runtime type

## Goal

Every binding checks a value Rust cannot hold once, where it converts into the runtime's
type, as [AGENTS.md](/AGENTS.md) requires, rather than in each call it passes through: text
in Kotlin, Python, Go, Dart, and TypeScript; `char` and `NonZero<T>` in Kotlin, Python, Go,
Dart, and TypeScript; `usize`, `isize`, and `u128` where the native type is wider; and the
glue's own UTF-8 check on every string, which a checked `rs.Str` lets it skip.

## Plan

The [rs.* spike](/bench/ffi/rs.md#check-once-audit) audited each binding: Swift and C# hold
the rule already, the other managed bindings check text, `char`, and `NonZero` in every
call, Go returns an `error` from every call taking text for it alone, and the glue's
`from_utf8` checks every string in every binding.

- `rs.Str`, the text's UTF-8 held by the runtime, crosses where the language's string can
  hold what Rust's cannot (Kotlin, Python, Go, Dart, TypeScript), as C#'s `Str` does, with
  conversions to and from the native string that fail there; a call taking one copies and
  checks nothing.
- `NonZero<T>` and `char` cross as zero-cost checked wrappers where the language has them:
  a Kotlin value class, a Dart extension type, a Go named struct, and TypeScript and Python
  types checked at construction.
- A lossless scalar stays the language's own type, as an alias (`rs.Bool`, `rs.U32`).

## Audit

- deps

## Waiting

- Maintainer: Python's `int`, JavaScript's number, and Dart's `int` have no fixed width, and an untyped Python or JavaScript caller can pass any value whatever the types say, so the glue must range-check `u8` through `u64` and `usize` at each call for Rust's safety, and a wrapper object per integer would cost a Python call 30 to 50 ns where the check costs one. Should AGENTS.md's check-once rule say so?
  - Amend AGENTS.md: a dynamically typed binding checks a scalar at the call (Recommended) - the call is the only conversion such a value has, and wrappers would be slower and still need the check
  - Wrap every narrower integer in Python, TypeScript, and Dart too - the rule as written, at an object or a check per integer and a breaking API in three bindings
- Maintainer: Should a function taking text accept only `rs.Str` in Kotlin, Python, Go, Dart, and TypeScript (as AGENTS.md's rule reads, a breaking change to every such function), or also the native string, converted and checked in the call?
  - `rs.Str` only (Recommended) - fails once at conversion, re-encodes nothing, and drops Go's `error` from calls that only took text
  - Also the native string - keeps today's calls compiling, at a check and an encoding in each call, which AGENTS.md rules out

## Related

- [Spike shared rs runtime](/quest/m1/ffi-rs/multi-package-spike.md) - where `rs.Str` and the wrappers live
