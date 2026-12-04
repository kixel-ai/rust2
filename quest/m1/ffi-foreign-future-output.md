# [XL] Support concrete foreign future outputs in rust2-ffi

## Goal

`rust2-ffi` takes a foreign-supplied future whose `Output` is a concrete type Rust inspects, such as `impl Future<Output = u32>` or `impl Future<Output = Result<Frame, Error>>`, from every binding: C, C++, Python, Kotlin, Swift, Go, Dart, C#, and TypeScript on web, Node, and React Native. Today the collector refuses every concrete `F::Output` but `()`.

An unconstrained generic `F::Output` already crosses every binding as an opaque payload, which carries the input's value or its error ([#1325](https://github.com/kixel-ai/rust2/pull/1325)).

Non-goal: exposing Rust's `Poll` or `Context` internals to foreign callers beyond what the binding's async bridge needs.

## Plan

Decided 2026-12-01 (maintainer, `/quest-import` interview):

- ✅ Support concrete Rust-inspected `F::Output` lowered from every binding into Rust on completion, beside the generic payload.
- ✅ Generate a typed C poll callback for each distinct output shape so the compiler checks the result slot. The maintainer rejected a common callback with an erased result pointer. [Decision](https://github.com/kixel-ai/rust2/pull/1239#issuecomment-7353838089)

Guidance:

- The collector's future candidates (`choose` in `ffi/src/collect.rs`) can offer `Pin<Box<dyn Future<Output = T> + Send>>` for a bound that fixes the output. rust2-std's `ForeignOutput<C>` already lifts a typed slot after a ready poll.
- Foreign-to-Rust values today cover only closures' and callbacks' returns: scalars, `String`, and opaque values, with `String` errors. A concrete output needs the exporter's full value, object, record, list, and `Result` types, so each binding must lower them into Rust with ownership, cancellation, and error paths intact.
- Prove `Result`, record, object, and primitive outputs with differential tests against native Rust in `ffi/fixtures/api` across every binding.

## Waiting

- Maintainer: How does a binding hand a concrete output to Rust through its typed poll callback? The slot's C type is fixed per output shape either way; the choice is who owns the memory a value points into.
  - Setter call (Recommended) - the poll gets an opaque typed cell, such as `<prefix>_u32_slot *`, and calls an exported `<prefix>_<shape>_slot_set(slot, value)`, or `_fail(slot, error)` for a `Result`, before it returns; the value is lent for that call, as any call's parameter is, so each binding reuses its existing parameter lowering for records, objects, lists, and strings.
  - Out pointer - the poll writes `T`'s by-value parameter form to `T *out`, as `*out = 42`, lent until the next call on the future; simplest for C, but every other binding must keep the lowered memory alive inside its future and needs its own lowering path into the slot.
