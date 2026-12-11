# [M] Catch binding signature breaks and exhaustive enum additions in the FFI baseline

## Goal

`rust2-ffi --baseline api.json` catches both generator-induced per-language signature breaks (even when the Rust API is unchanged) and added variants on any enum that generated bindings expose exhaustively, before `moq` cuts its first stable release.

Non-goal: shelling out to external language toolchains (`go doc`, `tsc`, `python3`) from `rust2-ffi`.

## Plan

Two blind spots in `ffi/src/lock.rs` allow source-breaking releases to pass `--baseline api.json` today:

1. `api.json` locks the Rust API and per-language public identifier names (`Names`), not the rendered signatures each language emits. Upgrading `rust2` with unchanged Rust source can silently change a Kotlin/Swift/TypeScript/Go/Python/Dart/C#/C/C++ type mapping and ship a breaking change in a patch or minor release.
2. `ffi/src/lock.rs:832` checks added enum variants only when `e.exhaustive` is true, allowing variant additions on `#[non_exhaustive]` enums. However, Kotlin (`enum class` / `sealed class`), Swift (`public enum`), Dart (`enum` / `sealed class`), and TypeScript (string/tagged unions) all emit exhaustive enum types regardless of `#[non_exhaustive]`, so adding a variant breaks caller `when`/`switch` exhaustiveness.

Decided 2026-12-01 (maintainer, `/quest-import` interview):

- ✅ Lock-only for `#[non_exhaustive]` enums: keep idiomatic exhaustive enums, sealed classes, and unions in Kotlin, Swift, Dart, and TypeScript, and make `ffi/src/lock.rs` flag any added enum variant as a breaking change across bindings that expose it exhaustively (rejected: emitting non-exhaustive open types for `#[non_exhaustive]` enums, which trades away exhaustive matching ergonomics).

Guidance:

- Have each generator emit a per-item rendered-signature table directly into `api.json` alongside `lock::Names` (keyed by the same stable item keys in `ffi/src/lock.rs`) so `rust2-ffi --baseline` stays self-contained with zero external tool invocations.
- Save a web API manifest artifact alongside each release in `.github/workflows/bindings.yml` (today the release `api.json` comes from the native export while the separate web export gets no `--baseline` and its manifest is deleted during packaging), and pass the previous compatible web release artifact to the web export's `--baseline` so TypeScript-only signature breaks cannot slip into npm or JSR.
- Adding a new method/item adds a new key and passes; changing an existing item's rendered signature fails with language, item, old vs new signature, and Rust span. Degrade cleanly on older `api.json` baselines that predate the signature table, matching the existing missing-`names` path.
- Update `ffi/src/lock.rs` to reject added variants on enums exposed exhaustively by generated bindings, with unit and fixture tests covering generator-only type changes and `#[non_exhaustive]` variant additions across languages.
- Sequence after [m1/ffi-split](/quest/m1/ffi-split/README.md), [m1/ffi-rs](/quest/m1/ffi-rs/README.md), [m1/ffi-refs](/quest/m1/ffi-refs/README.md), and [m1/ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md) settle so all 10 backend generators aren't rebased mid-flight.

## Required

- [Split rust2-ffi into stable per-language crates](/quest/m1/ffi-split/README.md) - avoids rebasing signature tables across moved backend crates
- [m1/ffi-rs](/quest/m1/ffi-rs/README.md) - waits for active generator and `rust2-std` packaging churn to settle before adding per-generator signature tables
- [Runtime-checked references and lazy iterators](/quest/m1/ffi-refs/README.md) - waits for `Ref<T>`/`RefMut<T>` and lazy iterator signature changes across bindings to land before locking baseline signatures
- [Per-language native surfaces](/quest/m1/ffi-native-surfaces/README.md) - waits for per-language native borrow/iterator surfaces to settle before locking rendered signatures

## Closes

- [#1178](https://github.com/kixel-ai/rust2/issues/1178)
- [#1181](https://github.com/kixel-ai/rust2/issues/1181)
