# [L] Bypass the C ABI and byte codec in rust2-kt with direct JNI and TLS direct buffers

## Goal

Eliminate C-ABI `#[repr(C)]` mirror structs, per-call `__Writer` `ByteBuffer`/`ByteArray` allocations, and JNI `CallStaticObjectMethodA` `__return` upcalls from `rust2-kt` by calling Rust items directly from JNI over `std_ref`, keeping records as Kotlin `data class` value types decoded via flat scalar arguments and a reusable thread-local direct `ByteBuffer`, passing `Str` via trusted UTF-8 (`Buf::text`) with cached `toString()`, removing per-byte JNI `Bytes.get(i)`, and eliminating double-polling of pending futures, verified across HotSpot and ART.

Non-goals: switching Kotlin records from `data class` value types to disposable Rust-backed handles, dropping Kotlin 2.2 / JVM 1.8 / Android API 26 compatibility, or implementing legacy `Object::lent`/`Lender` in the rewritten glue.

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` in `rust2`):
- ✅ **Bypass the C ABI in `rust2-kt` directly** after `std_ref` migration (matching `node-native-api.md`'s sequencing so only `std_ref` is implemented; rejected: spiking first; keeping the C ABI under Kotlin with incremental fixes only).
- ✅ **Keep records as Kotlin `data class` value types (no `close()`/disposal):** pass/return flat records via scalar JNI parameters / TLS direct `ByteBuffer` without `__Writer` allocations or JNI `__return` upcalls, relying on `Ref<Record>` for lazy zero-copy borrowed reads (rejected: moving records to disposable Rust-backed lazy-getter handles).
- ✅ **Trusted UTF-8 in direct JNI glue:** pass pre-validated `Str` UTF-8 bytes directly into Rust via `Buf::text()` / `from_utf8_unchecked` with zero public C symbol exposure (100% sound inside the JNI library).

Implementation:
- **Direct Rust calls & zero-upcall TLS direct `ByteBuffer` transport (`ffi/kt/src/lib.rs`, `ffi/kt/runtime/{jni.rs,rt.kt}`):**
  - Call the facade's Rust functions, methods, and traits directly from `Java_*` JNI entry points instead of lowering through C `#[repr(C)]` structs and `rt::List<C>` (dropping the duplicate `extern "C"` + `C-unwind` wrapper generation where JNI owns the build).
  - Replace per-call `__Writer` (`ByteBuffer.allocate(64)` -> `ByteArray` copy -> `GetByteArrayRegion` -> `Vec<u8>` -> `Box<dyn Any>`, `ffi/kt/runtime/rt.kt:7,271`, `ffi/kt/runtime/jni.rs:362-374,1536-1618`) and JNI `CallStaticObjectMethodA` `__return` upcalls (`ffi/kt/runtime/jni.rs:1677-1694`) with flat JNI parameters for small/scalar shapes and a reusable thread-local direct `ByteBuffer` (read/written directly via `GetDirectBufferAddress` with no copy and no upcall back into Java).
  - Eliminate per-call `NewGlobalRef`/`DeleteGlobalRef` on call-scoped (non-escaping) closures and readers (`ffi/kt/src/lib.rs:1570,1583`, `ffi/kt/runtime/jni.rs:1095-1105`), keeping local refs for call-scoped invocations.
- **Wrapper, `Bytes`, and async fixes (`ffi/kt/runtime/{std.kt,types.kt,rt.kt,jni.rs}`):**
  - Pass `Str` UTF-8 bytes via `Buf::text()` without re-running `from_utf8` in Rust; validate `Str(ByteArray)` in place without allocating and discarding a `String` (`ffi/kt/runtime/types.kt:442,1002-1007`); lazily cache `Str.toString()` UTF-16 decoding (`:460`).
  - Replace per-byte JNI `Bytes.get(i)` (`ffi/kt/runtime/std.kt:84`, `ffi/kt/runtime/jni.rs:853-856`) with direct `ByteBuffer` indexing over the lent slice, and compare/hash lent `Bytes` without copying into a heap `ByteArray` (`std.kt:167-178`).
  - Stop double-polling pending futures in `rt::start` (`ffi/kt/runtime/jni.rs:1181-1234`) and avoid allocating `__Signal` + 2 lambdas in Kotlin `await` for immediately ready futures (`ffi/kt/src/lib.rs:3965`).
  - Avoid `synchronized(o) {}` in `__Keep.fence` (`ffi/kt/runtime/rt.kt:909,928-930`) on JVM 9+ / Android API 28+ (`Reference.reachabilityFence` already fast-pathed; keep synchronized fallback strictly for `< API 28` if still supported, or remove once Android floor is API 28).
- **Verification:**
  - Verify on both HotSpot and Android ART (`just ffi android`, `just ffi bench-android`), keeping `ffi/surface/{api,moq}/kotlin.kt`, R8/ProGuard rules, and all Kotlin differential/shapes/protocol tests green.
  - Record before/after HotSpot and ART timings (including 16 KiB–1 MiB throughput and record returns) in `bench/ffi/README.md`.

## Required

- [Move rust2-ffi umbrella CLI and integration tests to stable](/quest/m1/ffi-split/stable-umbrella.md) - moves `rust2-ffi` and `ffi/tests` to stable before rewriting `rust2-kt`
- [Kotlin core Ref/RefMut and capability interfaces](/quest/m1/ffi-native-surfaces/kotlin.md) - migrates `rust2-kt` onto `std_ref` so the direct-glue rewrite implements only `std_ref`

## Related

- [Generalize MIR leaf proofs into tiered effect facts for Node, Python, and Kotlin](/quest/m1/ffi-boundary/mir-effect-tiers.md) - expands `@FastNative` to all `no_block` JNI methods
