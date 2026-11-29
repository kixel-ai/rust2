# [M] Omit C ABI exports in Kotlin, Python, and Node builds

## Goal

Kotlin (`kotlin`), Python (`python` and `python-abi3t`), and Node (`node`) builds of a `rust2-ffi` generated crate omit `#[unsafe(no_mangle)]` C ABI exports (`<prefix>_*`), exporting only each runtime's own entrypoints (`Java_*` for Kotlin, `PyInit__<prefix>` and `PyModExport__<prefix>` for `python`, `PyModExport__<prefix>` for `python-abi3t`, and `napi_register_module_v1` for Node), so LLVM dead-strips unused C thunks, shrinks dynamic symbol tables, and inlines single-caller `C-unwind` bodies into JNI wrappers.

## Plan

On `rust2` nightly `46160797506`'s `moq` stand-in, `--features kotlin` exports 13,831 dynamic symbols: 6,485 `Java_*` JNI entrypoints plus ~7,346 `moq_*` C ABI functions that Kotlin never calls dynamically. Those unused C exports cost 1.26 MiB of `.text` for `extern "C"` wrapper thunks (`export!` in `ffi/src/glue.rs`), ~0.7+ MiB of `.dynsym`/`.dynstr`/`.gnu.hash`/`.hash`/`.rela.dyn` plus `.eh_frame`, and prevent LLVM from inlining `moq_unwind_*` (4.44 MiB across 4,745 functions) into `Java_*`. Python wheels and Node addons carry the same unused C ABI exports.

Decided 2026-11-28 (maintainer, `/quest-plan` in rust2): ✅ omit C ABI exports in `kotlin`, `python`/`python-abi3t`, and `node` builds (rejected: keep additive features and add separate `*-only` features).

- Note that `ffi/justfile` builds `--features kotlin,dart,node` in a single library for local dev/bench runs (where C, C++, Swift, Go, Dart, C#, Kotlin, and Node share one build), while `ffi/release/package.py` and `ffi/release/backend.py` build each binding's library separately.
- Recommended Cargo feature wiring in `ffi/src/glue.rs`: give the generated crate a default `c` feature (`default = ["c"]`, with `dart = ["c"]` and `web = ["c"]` since Dart and Web call the C ABI directly). Gate `#[unsafe(no_mangle)]` and the `extern "C"` forwarding thunks (in `export!` and standalone runtime C exports) on `cfg(feature = "c")`, leaving internal `pub(crate)` functions callable by Kotlin/Python/Node glue.
  - Plain `cargo build` (and `just ffi bench`'s `--features kotlin,dart,node`) keeps exporting the C ABI unchanged.
  - `ffi/release/package.py` (`jvm_library`, `android_library`, wheel builds) and `ffi/release/backend.py` (sdist wheel builds) pass `--no-default-features --features <lang>`, as does any Node addon release build.
  - Alternatively, if `--features kotlin` alone (without `--no-default-features`) should drop C exports by default when neither `dart` nor `web` is enabled, verify that no test or consumer relies on calling C symbols from a `--features kotlin` / `python` / `node` build without also enabling `c`.
- Verify with `nm -D` / `readelf --dyn-syms` (or platform equivalents in `package.py` / `ffi/tests/fixtures.rs`) per binding and ABI that generated C ABI exports (`<prefix>_*`) are absent and each runtime's required entrypoints stay exported: `Java_*` (plus any facade-defined symbols like `JNI_OnLoad`) for Kotlin, both `PyInit__<prefix>` and `PyModExport__<prefix>` for `python` (`abi3`), `PyModExport__<prefix>` for `python-abi3t` (`ffi/src/python.rs:396-405`), and `napi_register_module_v1` for Node, while C archives still export every function in `exports.txt`.
- Measure before and after library sizes (raw and deflated) and verify `just ffi bench` shows no throughput regression, benchmarking the Kotlin and Node rows against libraries built with their release feature sets (without `c`) rather than only the shared `kotlin,dart,node` build (`ffi/justfile:873-878`).
- Update `ffi/README.md`, `ffi/release/README.md`, `ffi/release/test_package.py`, and `ffi/tests/`.
