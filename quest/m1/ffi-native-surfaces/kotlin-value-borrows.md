# [L] Kotlin value-node borrows

## Goal

Kotlin returns checked `Ref`s for borrows of value arguments through Rust-side value nodes, and `clone_return` and the owning-ABI fallbacks in `twin` are deleted.

Non-goals: moving `Ref`/`RefMut`/`BorrowedStr`/`BorrowedBytes` into `rust2.std` or collapsing non-object `Borrowed*` classes (tracked in [kotlin-std-borrows](/quest/m1/ffi-native-surfaces/kotlin-std-borrows.md)), rewriting JNI transport off the C ABI ([kotlin-direct-glue](/quest/m1/ffi-boundary/kotlin-direct-glue.md)), replacing call-scoped views on eligible non-escaping synchronous shared value inputs ([views](/bench/ffi/views.md#parameter-rule)), or exporting `&mut Vec`/`String`/`Bytes`/`BytesMut`/`Box<[u8]>` container handles ([mut-containers](/quest/m1/ffi-rs/mut-containers.md)).

## Plan

[PR #2013](https://github.com/kixel-ai/rust2/pull/2013) migrated Kotlin object borrows onto `std_ref`, and its advisor deferred Rust-side value nodes here, leaving `clone_return` (`ffi/kt/src/lib.rs:4478`) and owning-ABI fallbacks in `Gen::twin` (`ffi/kt/src/lib.rs:2774-2854`) in place so borrows of value arguments still silently copy into owned Kotlin values or fall back off the checked ABI.

Decided 2026-12-21 (maintainer, `/quest-import` in `rust2`):

- ✅ **Land before [kotlin-direct-glue](/quest/m1/ffi-boundary/kotlin-direct-glue.md)** so Kotlin exits the legacy owning-ABI/clone fallback path and unblocks [remove-legacy-lender](/quest/m1/ffi-refs/remove-legacy-lender.md) (rejected: folding into `kotlin-direct-glue`; accepting silent copies as a documented Kotlin exception).

Follow [ffi-refs/README.md](/quest/m1/ffi-refs/README.md) (rounds 1–4 and the 2026-12-16 amendment) and [bench/ffi/views.md](/bench/ffi/views.md#parameter-rule):

- **Rust-side value-node loans in `rust2-kt` (`ffi/kt/src/lib.rs`, `ffi/kt/runtime/{refs.kt,rt.kt,jni.rs}`):**
  - Expose explicit `AutoCloseable` Rust-owned value-node conversions backed by the C ABI's value-node helpers: `.asRef()` for `Str` (`_str_as_ref`), `Bytes`/slices (`_buf_as_ref`), containers (`Vec`, `String`, `Bytes`), records, and enums (`_as_ref` / `_copy_ref`), and `.asMut()` only for the non-container mutable values accepted by `mutable_value` in `ffi/c/src/abi.rs:2127` (records, enums, etc., keeping `&mut Vec`/`String`/`Bytes`/`BytesMut`/`Box<[u8]>` exclusively in [mut-containers](/quest/m1/ffi-rs/mut-containers.md)), all freed via `_ref_free`. Keep `.asRef()` copying only handle-free values, and use an explicit consuming conversion for handle-bearing records/lists so handles move rather than implicitly cloning (round 4).
  - Back each value-node loan with `_Native.__Handle` so closing it frees the Rust value node (and invalidates any derived `Ref`/`RefMut` with `Outlived`), while unclosed loans still reclaim on GC.
  - Keep call-scoped views for eligible non-escaping synchronous shared value inputs per [the parameter rule](/bench/ffi/views.md#parameter-rule) (accepting a value or a checked reference independently per argument in one signature, with explicit `.asRef()` available for reuse). Require checked value-node loans for every ineligible input: parameters that lend to any return slot (including tuples and errors), inputs to `async fn` futures, `&mut` value parameters, and handle-bearing values.
- **Delete `clone_return` and `Gen::twin` fallbacks (`ffi/kt/src/lib.rs`):**
  - Delete `clone_return` (`ffi/kt/src/lib.rs:4478`) and its `returned_cleanup` special path so borrowed returns from value arguments always return checked `Ref`/`RefMut` wrappers tied to the value-node lender instead of silently materializing owned copies.
  - Delete the owning-ABI fallback filters in `Gen::twin` (`ffi/kt/src/lib.rs:2774-2854`) — async futures taking borrowed text/bytes/slices/containers, handle-bearing value conversions, `Mut<T>` / `&mut` value parameters, non-object borrowed errors, compound/tuple/optional returns lending from values, and call-scoped value borrows — so every `self.abi.twin(f, owner)` crosses through `std_ref`.
- **Surface, docs, and differential verification:**
  - Update Kotlin surfaces so value-lending functions return checked `Ref`s (matching Go, e.g., `ffi/go/surface/api/go.txt:229`): `firstWord`, `head`, `wordView`, `labelName`, `textOf`, `suffix`, `pointsView`, `cowWords`, `arrayView`, `vecView`, `bytesView` (`ffi/kt/surface/api/kotlin.kt:3142-3164`), and `MuxCodecAacAdtsHeader.payload` (`ffi/kt/surface/moq/kotlin.kt`).
  - Update `ffi/README.md` and `ffi/kt/surface/{api,moq}/kotlin.kt` snapshots.
  - Add differential tests in `ffi/tests/api.kt` (and `Caller.java` where applicable) covering: value-node `.asRef()`/`.asMut()` reuse across calls, `Outlived` after releasing a value node while a returned `Ref` is still held, async futures holding value nodes across suspend/cancel, `&mut` value mutation without implicit write-back, borrowed errors and compound/optional returns from value nodes, and mixed view-or-loan calls on eligible shared inputs.

## Closes

- [#2094](https://github.com/kixel-ai/rust2/issues/2094)

## Related

- [Kotlin std borrow types and surface cleanup](/quest/m1/ffi-native-surfaces/kotlin-std-borrows.md) - moves the resulting borrow types into `rust2.std` and trims the borrowed surface next
- [Call-scoped views](/bench/ffi/views.md) - parameter eligibility rule for non-escaping synchronous shared inputs
