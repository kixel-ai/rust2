# [M] Intern 'static strings and bytes explicitly through std.StaticStr and std.StaticBytes

## Goal

A binding takes any interned `'static` string or byte-slice parameter as an explicit runtime wrapper (`std.StaticStr` or `std.StaticBytes`, named `rs::static_str`/`rs::static_bytes` in C++ and `std_static_str`/`std_static_bytes` in C) owned by each language's `std` package, while each loaded Rust export's `rust2-std` runtime (`rt::intern` / `rt::intern_bytes`) lazily interns each distinct content value once into its own runtime memory (including each web export's own `WebAssembly.Memory`) on first crossing. In every binding with constructors (C++, Swift, Go, Python, Kotlin, and TypeScript web/Node), construction validates text or captures an immutable byte snapshot once on the host; in C's types-only `std.h`, the wrapper is a non-consuming, caller-owned view. Callers commit explicitly to permanent allocation at the type boundary, reuse the wrapper across infallible calls and across separately loaded exports, and cannot accidentally leak unbounded dynamic inputs through ordinary string or byte parameters.

Non-goals: refusing `&'static str` / `&'static [u8]` parameters at export, capping interning inside generated calls (which would make infallible Rust signatures such as `Name::borrowed` fail dynamically), linking a Rust library into the pure per-language `std` packages, or promising pointer identity across separate WebAssembly instances or separate native libraries.

## Plan

Decided 2026-12-05 (maintainer, [PR #1403](https://github.com/kixel-ai/rust2/pull/1403#issuecomment-7442325016)): ✅ split out of `m1/ffi-agent-hardening`. All seven per-language `std` packages are now in the tree (`std-packages` retired 2026-12-10).

Decided 2026-12-11 (maintainer, `/quest-run`): replan requested after pre-start advisor findings in [#1606](https://github.com/kixel-ai/rust2/issues/1606) showed that the per-language `std` packages link no Rust, each web export owns its own `WebAssembly.Memory`, `Collector::borrows` already marks `Der::from_slice` and `CertificateDer::from_slice` as `interned`, and the quest should follow `check-once` and `ffi-split`.

Decided 2026-12-11 (maintainer, `/quest-run`): ✅ shared immutable host wrappers in `std` (C's `std.h` provides a non-consuming view) with lazy per-export interning in Rust via `rt::intern` / `rt::intern_bytes` (rejected: export-scoped eager intern handles).

Decided 2026-12-11 (maintainer, `/quest-run`): ✅ wrap every `param.interned` parameter uniformly as `StaticStr` / `StaticBytes`, including `Der::from_slice` and `CertificateDer::from_slice` (rejected: leaving shorter-lifetime parameters to `ffi-refs`).

Design:

- **Where interning happens (host `std` wrappers + export-owned Rust intern tables):**
  - **Pure host wrappers in all seven per-language `std` packages (unreleased ABI 2, linking no Rust):**
    - **C (`ffi/runtime/std.h`, types-only):** add `std_static_str` and `std_static_bytes` as **non-consuming, caller-borrowed views** (`const uint8_t *ptr; size_t len;`, with no `owner` field and no helper functions, keeping `std.h` freestanding). Because C has no copying or validating constructor, the caller must keep the backing memory live and unchanged across every call that passes the wrapper; because the glue never consumes or frees it, reusing the same wrapper across calls and exports is safe.
    - **Constructed bindings (C++, Swift, Go, Python, Kotlin, TypeScript web/Node):** add immutable `StaticStr` and `StaticBytes` (`rs::static_str` / `rs::static_bytes` in `ffi/runtime/std.hpp`; `StaticStr` / `StaticBytes` in `ffi/runtime/std.swift`, `ffi/runtime/go/std/`, `ffi/runtime/std.py`, `ffi/runtime/types.kt`, and `ffi/runtime/std.ts` using `#private`-field classes matching `Bytes` and [check-once](/quest/m1/ffi-rs/check-once.md)). `StaticStr` validates UTF-8 / rejects lone surrogates once at construction (and accepts `std.Str` where the language has one); `StaticBytes` copies mutable byte inputs (`Uint8Array`, `ByteArray`, `[]byte`, `bytearray`/`memoryview`, C++ spans) into an owned immutable snapshot at construction so later caller mutation of the source buffer cannot alter what Rust interns.
  - **Existing per-export intern tables in Rust (`ffi/runtime/std/lib.rs`):** the host wrappers hold no Rust state or Wasm addresses, so each loaded Rust export keeps its existing content-keyed `INTERNED` `Mutex<BTreeSet>` (`rt::intern` / `rt::intern_bytes`) in its own runtime memory (including each web export's own `WebAssembly.Memory` from `ffi/runtime/rt.ts`'s `load()`). On first crossing of a distinct value into an export, that export interns it lazily and lends that `&'static` slice to later calls with equal bytes, preserving `Name::shares` content deduplication across separate constructions within one loaded runtime (not across separate Wasm instances or separately linked native libraries). CPython and JNI glue pass `StaticStr`'s pre-validated UTF-8 via `Buf::text` to skip redundant UTF-8 re-checking; C-ABI entry points (C, C++, Swift, Go, web, Node) keep `rust2-std`'s per-call UTF-8 check since any C caller reaches them, and the glue reads `std_static_str`/`std_static_bytes` as non-consuming views rather than consuming a `std_buf` owner. No host-side pointer cache is added without profiling evidence.
- **Reconciling `Collector::borrows` (`Der::from_slice` and `CertificateDer::from_slice`):**
  - `Collector::borrows` (`ffi/extract/src/collect.rs`) already sets `param.interned = true` on both explicit `'static` parameters (`Name::borrowed`, `Path::from_static`) and `&'a str` / `&'a [u8]` parameters of lifetime-only objects exported at `'static` (`Der::from_slice(&'a [u8])` in `ffi/fixtures/api/src/lib.rs`, and `rustls_pki_types::CertificateDer::from_slice(&'a [u8])` / `Der::from_slice(&'a [u8])` in `moq`).
  - Map every `param.interned` parameter uniformly across all eight backends to `StaticStr` / `StaticBytes` directly (no compatibility overload, updating `ffi/README.md` and `ffi/surface/` snapshots) so every signature that calls `rt::intern` / `rt::intern_bytes` makes its permanent allocation explicit; if [ffi-refs](/quest/m1/ffi-refs/README.md) later switches lifetime-parameterized constructors like `CertificateDer::from_slice` to `Ref<[u8]>` borrows instead of interning, they stop setting `param.interned` and switch to `Ref<[u8]>` then.
- **Baseline break detection (`--baseline`):**
  - Pre-wrapper `api.json` baselines already record `param.interned = true`. Bump `abi::RULES` (from `1` to `2` in `rust2-c`, currently `ffi/src/abi.rs:386`, updating its doc comment to record that rules 2 covers interned parameters becoming `StaticStr`/`StaticBytes` wrappers) and extend `lock.rs::breaks` (following the `rules < 1` pattern at `ffi/src/lock.rs:347-360`) so baselines with `rules < 2` report a break on every function with an `interned` parameter. Add an old-baseline test proving `--baseline` catches the break.
- **Verification:**
  - In every binding: test that two independently constructed equal `StaticStr` / `StaticBytes` values deduplicate within one export (`Name::shares` stays true, matching `ffi/fixtures/api/examples/transcript.rs`), and in C test reusing one `std_static_str`/`std_static_bytes` across multiple calls without consuming it.
  - In every constructed binding (C++, Swift, Go, Python, Kotlin, Web WASM, Node-API): test that mutating the original byte buffer after constructing `StaticBytes` does not change what Rust receives, and where the language can represent invalid text, test that invalid text fails once at `StaticStr` construction.
  - Cross-export reuse: add assertions to the existing two-export harnesses (`ffi/tests/instances.ts` for separate web `WebAssembly.Memory` instances, and `ffi/tests/fixtures.rs`'s `two_exports_share_std`, `two_exports_share_std_swift`, and `two_exports_share_kotlin_std`) passing one `StaticStr` / `StaticBytes` into both exports.

## Required

- [Check each binding's values once, at conversion into a runtime type](/quest/m1/ffi-rs/check-once.md) - settles the TypeScript check-once `@rust2/std` wrapper surface that `StaticStr` and `StaticBytes` follow
- [Split rust2-ffi into stable per-language crates](/quest/m1/ffi-split/README.md) - moves every backend's generator and `std` package assets into per-language crates so the eight-language wrapper changes land once in their final layout

## Closes

- [#1606](https://github.com/kixel-ai/rust2/issues/1606)
