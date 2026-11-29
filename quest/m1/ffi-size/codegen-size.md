# [L] Shrink generated glue and native links with ELF ICF, glue opt-level, and codegen audit

## Goal

Native libraries across every `rust2-ffi` binding package (including static libraries in Swift, React Native, Go, and C, and shared libraries in Maven, Python, Dart, C, and Node) are measurably smaller with zero throughput regression on `just ffi bench` (and `just ffi bench-android`), through ELF linker ICF, benchmarked size optimization of the generated glue crate, and a glue codegen size pass.

## Plan

On `rust2` nightly `46160797506`, `moq`'s stand-in `jni/x86_64/libmoq.so` has 28.47 MiB of `.text` across 45,038 functions, of which 8.15 MiB (28.6%) is `rust2-ffi` glue (`moq::*` 5.24 MiB, `Java_*` 1.65 MiB, `moq_*` 1.26 MiB), and `core`/`alloc`/`std` generics add 4.88 MiB (12,139 functions, heavily duplicated drop glue and collection monomorphizations). That glue overhead bloats every binding package, pushing `moq-ffi-react-native`'s npm tarball to 99.7 MB (about half npm's ~200 MB limit) and `moq-ffi-swift` to 285 MB.

Decided 2026-11-28 (maintainer, `/quest-plan` in rust2): ✅ pursue all three levers together (ELF `-Wl,--icf=safe`, benchmarked `opt-level = "s"` on the generated glue crate, and a C-ABI/JNI/Python/Node glue codegen audit), gated on zero throughput regression in `just ffi bench` (rejected: ELF `--icf=safe` only; none).

1. **ELF Identical Code Folding (`-Wl,--icf=safe`):**
   - Android NDK and Linux `cargo-zigbuild` link with `lld` (covering 5 of 7 Maven targets plus Linux wheels, C shared libs, and Dart). Pass `-Wl,--icf=safe` for ELF `cdylib` links (via the generated crate's `build.rs` or `package.py`, checking linker support cleanly so GNU `ld` on a user's machine does not break). Measure raw and deflated savings across Linux x64/arm64 and Android ABIs; check whether macOS `ld64` or MSVC `/OPT:ICF` has any remaining gap.
2. **Glue crate `opt-level = "s"` (or `"z"`):**
   - Unlike UniFFI (whose per-byte `Vec<u8>` copy loop regressed 2.6x to 6.8x under `opt-level = "s"`), `rust2-ffi`'s hot `Bytes` path uses zero-copy lends and bulk `memcpy` / JNI array copies.
   - Benchmark compiling the generated glue crate (`<crate>-ffi`) at `opt-level = "s"` (and `"z"`) while keeping dependencies (`moq-net`, codecs, crypto, etc.) at the consumer's `opt-level = 3` (e.g. `[profile.release] opt-level = "s"` + `[profile.release.package."*"] opt-level = 3`, or preserving the consumer's per-package overrides).
   - **Important `PROVEN` interaction:** `ffi/src/glue.rs`'s generated `build.rs` compares `OPT_LEVEL` against `check.opt_level` (`ffi/src/glue.rs:153`) to set `cfg(rust2_ffi_proven)`. If only the generated glue crate changes `opt-level` while the facade and its dependencies stay at the check's profile, `PROVEN` must still hold so `@FastNative` (Kotlin), GIL-kept leaves (Python), and isolate leaves (Dart) stay enabled. Verify this in tests (`__proven` / leaf checks).
   - Adopt only if `just ffi bench` (and `just ffi bench-android` if available) shows no throughput regression.
3. **Glue codegen size audit:**
   - Profile the generated glue functions (`moq::*`, `Java_*`, PyO3, Node, and C-ABI bodies) after [private-abi](/quest/m1/ffi-size/private-abi.md) lands (which already removes unused C thunks and enables `moq_unwind_*` inlining in Kotlin).
   - Factor repeated per-function boilerplate (handle borrow/check scaffolding, UTF-16/UTF-8 conversion, exception throwing, future poll/start wrappers, record encode/decode helpers) into shared non-generic helpers in `ffi/runtime/` (`rt.rs`, `jni.rs`, `python.rs`, `node.rs`), and check whether `#[inline(always)]` in `rt/borrow.rs` / `rt.rs` inflates cold wrappers more than it helps hot paths.
   - Keep `just ffi bench` flat or faster on every language, and keep every surface and protocol test passing.

## Related

- [Omit C ABI exports in Kotlin, Python, and Node builds](/quest/m1/ffi-size/private-abi.md) - removes unused C thunks and unblocks inlining `moq_unwind_*` into `Java_*`, so profile the glue audit after or alongside it
