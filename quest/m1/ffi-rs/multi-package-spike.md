# [L] Spike shared rs runtime and multi-package rust2-ffi exports

## Goal

Produce a measured architectural report for extracting a shared `rs` runtime package per binding language and splitting monolithic `rust2-ffi` facades (such as `moq-ffi`) into separate packages (`moq-net`, `moq-video`, `moq-audio`) that share `rs.*` types and cross-crate handles, comparing co-versioned Rust `dylib` linking against C-ABI cross-package imports across every target platform.

## Plan

Today every `rust2-ffi` export compiles one monolithic native library and vendors its own copy of `rt.*` under `<prefix>` (`moq.Bytes`, `moq.Duration`; in raw-source Kotlin builds outside Maven, duplicate `FastNative.kt` fallbacks also collide under D8 when two exports live in one app). In `moq`, both `moq-video` and `moq-audio` depend directly on `moq-net`, `moq-mux`, `hang`, `kio`, `bytes`, and `tokio`, so splitting `moq-ffi` requires sharing both the `rs` runtime and cross-crate Rust types without UB (separate `cdylib`s embed separate copies of `std`, allocators, `TypeId`s, `rt::Borrow` tables, and `tokio` runtimes).

Decided 2026-11-29 (maintainer, `/quest-plan` in rust2):

- ✅ Spike extracting a shared `rs` binding package across languages and compare both native linking strategies side by side (rejected: co-versioned Rust `dylib` only; independent C-ABI `cdylib`s only).
- ✅ Non-goal: dynamically linking Rust's unstable `libstd.so` across independently versioned releases.

### Two layers to spike

1. **Shared `rs` binding-language package (every target)**:
   - Design one shared runtime package per language (`@rust2/rs` for web/Node/RN, Maven `rs` omitting the `FastNative.kt` fallback as `ffi/release/package.py` already does against `android.jar`, SwiftPM `Rust2RS`, Python `rust2_rs`, Go `rt`, Dart `rust2_rs`, C# `Rust2.Rs`, C/C++ `rs.h`/`rs.hpp`) owning `Bytes`, `Vec`, `String`, `Duration`, `IpAddr`/`SocketAddr`, `U128`, `NonZero`, `Waker`, `Status`, and shared runtime helpers so multiple exported packages interoperate on one type system.
2. **Native library splitting (prototype on `moq-net` + a dependent crate such as `moq-mux` or `moq-video`)**:
   - **Strategy A: Co-versioned Rust `dylib` on dynamic platforms + unified static/WASM builds elsewhere**:
     - Build one co-versioned workspace release (`libmoq_core.so` / `libmoq_net.so` / `libmoq_video.so` / `libmoq_audio.so` via `dylib` / `-C prefer-dynamic`) on Android, Linux, macOS, Windows, Python, Dart, Node, and C#.
     - Measure total size, net-only download size, startup/load time, symbol visibility, Android AAR multi-library packaging and R8 rules, Python `auditwheel`/`delocate`/`delvewheel` shared-library coordination, and Dart native-asset hooks.
     - On platforms where dynamic linking is non-viable (iOS static XCFrameworks, Go static `cgo` archives, `wasm32-wasip1` where separate `.wasm` modules have separate linear memories), prototype feature-composed single-binary bundles or source/rlib composition.
   - **Strategy B: Independent C-ABI `cdylib`s (`rust2-ffi --import <dep>/api.json`) + owning-library `rs` vtables**:
     - Give `rs.Buf` a `free` callback and keep foreign `rs.Vec`s opaque, dispatching operations that can grow, reallocate, or drop them back to the allocating library (never reconstructing a foreign `rs.Vec` as a local `Vec` on another allocator); import upstream crate types as opaque C-ABI handles from `<dep>/api.json`.
     - Measure duplicated `std`/`tokio` size per `.so`, cross-crate call overhead, and what breaks when `moq-video`/`moq-audio` directly access `moq-net`/`moq-mux`/`hang` Rust internals rather than their exported C ABI.

### Open design calls the report must answer

1. Which native linking strategy (Strategy A, Strategy B, or a hybrid per crate boundary) to adopt for splitting `moq-net`, `moq-video`, and `moq-audio`.
2. How static and WASM targets (iOS XCFramework, Go module, web npm package) deliver optional crates without forcing net-only apps to ship codecs.
3. Contract and version-compatibility rules for the shared `rs` package across multiple exported libraries in one process.

Record the measured comparison and recommend the follow-up implementation quests.

## Related

- [Shrink rust2-ffi binding packages](/quest/m1/ffi-size/README.md) - splitting codecs out of `moq-net` directly lowers net-only package size
- [rs.* std wrappers](/bench/ffi/rs.md) - the spike report defining the `rs.*` types the shared `rs` package exports
- [Mutable containers](/quest/m1/ffi-rs/mut-containers.md), [value gaps](/quest/m1/ffi-rs/value-gaps.md), and [check-once types](/quest/m1/ffi-rs/check-once.md) - the `rs.*` types it would hold
