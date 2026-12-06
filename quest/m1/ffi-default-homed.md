# [S] Home Record and Enum Default containing a non-Send handle

## Goal

Emit and call `<stem>_default_homed` for exported `Record` and `Enum` `Default` implementations that hold a `!Send` handle across Go, Dart, Node, and React Native, so calling `Default` never creates a `!Send` handle on a transient thread and fails at runtime with `wrong thread`. Non-goal: changing `Default` for `Send` values.

## Plan

- In `ffi/extract/src/collect.rs`, a `Copy + !Send` struct exports as `Decl::Object` (`copy: true, send: false`) and is permitted in `Record`/`Enum` fields with `traits.default` exported. Normal functions returning such a record or enum are already homed via `Abi::homed()` (`ffi/src/abi.rs:1537-1564`), which walks `api.handles(...)`.
- `claim_all()` (`ffi/src/abi.rs:2168-2170`), `value_functions()` (`ffi/src/c.rs:596-603`), `value_traits()` (`ffi/src/glue.rs:2597-2602`), and the Go/Dart/Node callers (`ffi/src/go.rs:2124-2131`, `ffi/src/dart.rs:2384-2387`, `ffi/src/web.rs:3477-3480`) currently only emit and call `_default_homed` for `Object`, not `Record` or `Enum`.
- Extend `_default_homed` emission and call sites to `Record` and `Enum` whenever `api.handles(...)` contains a `!Send` object (including `ffi/src/jsi.rs` if [PR #1402](https://github.com/kixel-ai/rust2/pull/1402) has landed). No `rust2-std` ABI change is needed.
- Add a fixture `Record` (deriving `Default`) and `Enum` (implementing `Default` manually to return the variant carrying the `Copy + !Send` handle, since a derived enum `Default` only selects a unit variant) and exercise them from Go, Dart, Node, and React Native tests.

## Closes

- [#1433](https://github.com/kixel-ai/rust2/issues/1433)
