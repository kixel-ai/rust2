# [S] Dart bindings import under names no Rust item can take

## Goal

A Rust parameter, member or type named `ffi`, `typed`, `convert`, `dasync`, `isolate` or
`std` produces a Dart binding that compiles, with no public Dart name changed.

## Plan

Generated Dart calls through those import prefixes, and `RESERVED` in `ffi/src/dart.rs`
doesn't list them. So `fn f(ffi: String)` lowers a parameter `ffi` that shadows the prefix
in its own body. Found by review of [#1307](https://github.com/kixel-ai/rust2/pull/1307),
which adds `std`.

Decided with the maintainer on 2026-12-04, in /quest-import:

- ✅ Import every prefix under a `$` name (`$ffi`, `$convert`, ...), in imports, templates,
  helpers and emitted expressions alike. Dart identifiers may hold `$` and Rust's can't,
  so no lowered Rust name can collide (rejected: adding them to `RESERVED`, which renames
  APIs such as moq's `Timestamp.convert` to `convert_`; renaming a member only where its
  body uses the prefix, which lets a template change rename public API).

Verify with a fixture that names a parameter, a member and a type after each prefix, run
through the Dart analyzer and a build. Check that the public surface and named arguments
stay unchanged.

## Closes

- [#1315](https://github.com/kixel-ai/rust2/issues/1315)
