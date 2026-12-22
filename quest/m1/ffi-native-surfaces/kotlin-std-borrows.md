# [L] Move Kotlin borrow types into rust2.std and trim the borrowed surface

## Goal

Every export shares `rust2.std`'s borrow types, Java bridges are not public on interfaces, and owned and borrowed values compare in both directions.

Non-goals: removing per-object capability interfaces (`FooRef`/`FooRefMut`) or per-object borrowed classes (`BorrowedFoo`/`BorrowedFooMut`, needed because Kotlin lacks conditional conformance on generic `Ref<T>`), the generated interfaces telling apart Rust types that share a Kotlin type (`RustVecPoint`), which each export declares for its own types, rewriting JNI transport off the C ABI ([kotlin-direct-glue](/quest/m1/ffi-boundary/kotlin-direct-glue.md)), or adding `inline`+`contract` `with*` helpers ([kotlin-go-ergonomics](/quest/m2/ffi-ergonomics/kotlin-go-ergonomics.md)).

## Plan

[PR #2013](https://github.com/kixel-ai/rust2/pull/2013) inlined `ffi/kt/runtime/refs.kt` into every export's package, exposed public `` `*-java` `` bridges on `FooRef`/`FooRefMut` interfaces (105 lines in MoQ), missed `lowered` unsigned integers in `object_method` detection (`ClashReaderRef.wait(ms: ULong)` with `@JvmName("wait_")`), and left `compareTo`/`partialCompareTo` asymmetric between owned and borrowed objects. [PR #2142](https://github.com/kixel-ai/rust2/pull/2142) already gave every borrowed non-object value the one generic `Ref<T>`/`RefMut<T>` and put `Arg<T>` in `rust2.std`.

Decided 2026-12-21 (maintainer, `/quest-import` in `rust2`):

- ✅ **Do the full `rust2.std` borrow-type consolidation and public API cleanup now before v1**, sequenced after [PR #2142](https://github.com/kixel-ai/rust2/pull/2142) since both edit `ffi/kt/src/lib.rs` (rejected: splitting only small fixes and keeping per-export borrow types; leaving per-export types and generated borrowed classes as-is).

Implementation:

- **Share borrow types and handle runtime in `rust2.std` (`ffi/kt/runtime/{refs.kt,rt.kt,std.kt,jni.rs}`, `ffi/kt/src/lib.rs`):**
  - Move `Ref<T>`, `RefMut<T>`, `BorrowedStr`, `BorrowedBytes`, and their `Mut` classes out of per-export inline `REFS` (`ffi/kt/src/lib.rs:51,274`) into `package rust2.std`.
  - Because `ffi/kt/runtime/refs.kt:1-51` holds per-export `_Native.__Handle` (`ffi/kt/runtime/rt.kt:551`), `_Native.__Keep`, and `_Native.__copy_ref`, move the borrow and handle runtime into `rust2.std` with `@RuntimeApi` per-library callbacks into the library that created each borrow or handle (for copy, close, and drain). Do **not** route `ref_bytes` or `__close_drain` through `rust2.std.Natives` / `register_std`, which binds to the last library loaded (`ffi/kt/runtime/jni.rs:794-796`) and would record holds or drain against the wrong library's static borrow `TABLE` / thread-local state (`ffi/std/lib.rs:1453,2796-2806`, `ffi/std/refs.rs:631`, `bench/ffi/multi-package.md:378`).
  - Because `rust2.std` ships as a separate compiled Maven package, Kotlin `internal` members are inaccessible from generated bindings in other packages: annotate cross-package constructors, raw-field accessors, and handle hooks with `@RuntimeApi` (matching `Bytes` in `ffi/kt/runtime/std.kt:153-220` and already opted-in at `ffi/kt/src/lib.rs:255`, plus `@JvmSynthetic` to hide them from plain Java).
  - Move `Ref`, `RefMut`, `BorrowedStr`, `BorrowedBytes`, and their `Mut` classes' names from `TAKEN` (`ffi/kt/src/lib.rs:624-643`) into `STD_NAMES` (`ffi/kt/src/lib.rs:69`), and add the new `rust2.std` file(s) to `STD` (`ffi/kt/src/lib.rs:59-63`).
- **Hide Java bridges from public Kotlin interfaces (`ffi/kt/src/lib.rs:5496`):**
  - Stop emitting public `` `*-java` `` methods on `FooRef`/`FooRefMut` sealed interfaces (`ffi/kt/surface/api/kotlin.kt:986,1001`; 105 non-`internal` `` `-java` `` lines in `ffi/kt/surface/moq/kotlin.kt`). Keep Java value-class bridges `internal` on concrete implementing classes (and/or companion/static helpers where Java accesses an interface method taking or returning a value class) so Kotlin's public interface surface has zero `` `-java` `` methods while `ffi/tests/Caller.java` stays green.
- **Fix `object_method` detection for lowered unsigned parameters (`ffi/kt/src/lib.rs:4153-4163`):**
  - Reuse `lowered(&p.ty)` (`ffi/kt/src/lib.rs:6059-6072`, matching `jvm_named` at `:4047`) when computing `object_params` in `Gen::spelled`, so `ClashReaderRef.wait(ms: ULong)` (`ffi/kt/surface/api/kotlin.kt:2322-2323`) renames cleanly to `wait_` instead of emitting `@JvmName("wait_")` on an interface under `@Suppress("INAPPLICABLE_JVM_NAME")`.
- **Make owned/borrowed ordering symmetric (`ffi/kt/src/lib.rs:2195-2255,3213-3290`):**
  - Have `FooRef` extend `Comparable<FooRef>` when `Ord` and declare `fun partialCompareTo(other: FooRef): kotlin.Int?` when `PartialOrd`, wiring owned `Foo`, `BorrowedFoo`, and `BorrowedFooMut` onto the checked `_cmp_ref` / `_partial_cmp_ref` native glue (already generated at `ffi/kt/src/lib.rs:3213-3228`) so `owned.compareTo(borrowed)`, `borrowed.compareTo(owned)`, `owned.partialCompareTo(borrowed)`, and `borrowed.partialCompareTo(owned)` all work in both directions (`ffi/kt/surface/api/kotlin.kt:2124,2138-2139`).
- **Packaging, versioning, and multi-library verification (`ffi/release/package.py:1189`, `ffi/release/std.json`, `sh/dispatch.sh:95`):**
  - Add any new `rust2.std` Kotlin source file(s) to `STD_FILES["kotlin"]` in `ffi/release/package.py:1189` and to `[package]`'s `kt/runtime/` match in `sh/dispatch.sh:95`.
  - Bump `ffi/release/std.json`'s `kotlin` version as a breaking API/ABI change if `0.2.0` is already frozen on `release` (or keep/bump on the ABI line as `package.py std --check --release` and `just ci` require; note `origin/main` is currently `0.2.0` while `origin/release` is `0.1.0`).
  - Add a test loading two separate exported Kotlin libraries (A then B) in one JVM app and verifying they share `rust2.std`'s borrow types cleanly and that copy, close, and drain on a borrow from A still execute against A's borrow table after B loads.
  - Update `ffi/README.md`, `ffi/kt/surface/{api,moq}/kotlin.kt`, `ffi/tests/api.kt`, and `ffi/tests/Caller.java`.

## Closes

- [#2093](https://github.com/kixel-ai/rust2/issues/2093)
