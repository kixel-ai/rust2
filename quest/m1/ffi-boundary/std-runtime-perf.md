# [M] Fix core ffi/std and C ABI runtime atomics, pool scans, double-boxing, and list copies

## Goal

Eliminate the measured hot-path, memory, and glue-size regressions in `ffi/std` and `ffi/c` — unconditional `SeqCst` fences on `Sync` borrows, double `node.bump()` on object drop, unlent `&mut` epoch bumps, eager `Node` allocation for objects that never lend, global O(N) `Derived` pool scans, non-union nested `Result`, duplicated async `make` IR, hardcoded `take = false` inside lists, and `Box<Owner>` double-boxing on immediately-copied `String` returns — verified with differential tests and before/after `bench/ffi` numbers.

Non-goals: deleting legacy `Object::lent`/`Lender` (owned by [remove-legacy-lender](/quest/m1/ffi-refs/remove-legacy-lender.md)), changing the four-word `std_ref` ABI layout, changing `Waker::lower`'s foreign-future ownership contract, or altering per-language public wrapper surfaces.

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` in `rust2`):
- ✅ **Drop `Box<Owner>` double-boxing on copied `String` returns** across all bindings while keeping host-copied checked `Str` (rejected: turning `std.Str` into a Rust-owned disposable handle; leaving `Box<Owner>` alloc+free on every returned string).

Decided 2026-12-15 (maintainer, `/quest-back` + pre-start `quest advise`):
- ✅ Fix Go/Swift list owner sharing directly instead of passing `take = true`, and split copied-string transport and nested `Result` union ABI migrations cleanly across bindings (rejected: bundling all ABI migrations into one unsplit PR or forcing `take = true` on Go/Swift lists).

Fixes in `ffi/std/` and `ffi/c/`:
- **Gate `Borrow::pinned()`'s `fence(SeqCst)` on `!Sync` types (`ffi/std/borrow.rs:209-239`):** parameterize `Borrow::take` by `const SYNC: bool` (or separate `take_sync` / `take_unsync`) so `Sync` types — which can never be pinned — skip `pinned()` and its unconditional `fence(SeqCst)` on every `&mut self`, `take`, `close`, and `Drop`.
- **Track `ever_lent` on `Node::state` and remove redundant drop/free work (`ffi/std/lib.rs:1990-1999,2608-2630,2990-2992`, `ffi/std/lend.rs`):**
  - Reserve one bit in `Node::state` indicating whether any `Ref`/`RefMut` was ever lent from the node; in `ExclusiveGuard::drop`, skip the out-of-line CAS `lend::bump` when unlent.
  - Eliminate the double `node.bump()` across `Object::free` + `Object::drop` (`Object::free` already bumps, then `Object::drop` runs `Borrow::take(TAKEN)` and `node.free()` bumps a second time).
  - Do **not** skip `Node` allocation based on `!checked` alone (unchecked objects such as `moq_meta_Consumer` can still lend epoch-checked `std_ref`s and C++ implicit borrows); allocate an object's `Node` lazily on first lend (matching `Owner::node` in `ffi/std/lib.rs:432-457`) or retain eager nodes for potential lenders while skipping `Node` allocation only when an object is statically proven neither checked nor able to lend.
- **Replace global stop-the-world `Derived::Pool::refill` (`ffi/std/refs.rs:212-230,251`):** replace the global `StaticMutex<Pool>` scan over every `Derived` node ever allocated across all chunks with per-lender retirement / thread-local free lists, verified under `loom` beside `ffi/tests/borrow.rs`.
- **Tagged `union` for nested `Result<T, E>` and eliminate dead `mem::zeroed()` (`ffi/c/src/glue.rs:2028-2043,1709,1722,2611,2722`, `ffi/c/src/header.rs:601-624`):** emit nested `Result<T, E>` as `{ bool ok; union { T value; E error; }; }` (halving struct size when `T` and `E` are non-trivial) and initialize only active fields instead of zeroing inactive union bytes.
- **Deduplicate async `make` IR (`ffi/c/src/glue.rs:3822-3892`):** share argument-lifting and future construction between `<fn>` and `<fn>_start` via an internal `#[inline(always)]` helper or shared entry rather than emitting the full `make` body verbatim twice per async export.
- **Allow ownership/refcount transfer for `Bytes`/`Str` inside lists (`ffi/c/src/glue.rs:1426`, `ffi/swift/runtime/rt.swift:808-809`, `ffi/go/runtime/ffi_cgo.go:512-513`):** lift `Bytes`/`String` elements inside owned `Vec`/`Array`/record lists with `take`/owner sharing when the caller transfers ownership, eliminating unnecessary per-element payload copies in `Vec<Bytes>` / `Vec<Frame>`.
- **Eliminate `Box<Owner>` double-boxing on immediately-copied `String` returns (`ffi/std/lib.rs:433-457,839-841`):** provide a lightweight non-`Owner` string return path (or direct `String`/`Vec<u8>` buffer header without boxing `Owner { vtable, bytes, OnceLock<Node> }`) for returns that bindings immediately copy and free. Keep `Waker::lower`'s owned `Box<std::task::Waker>` contract unchanged for foreign futures that retain the waker past `poll`.
- **Verification:** keep `ffi/tests/abi.rs` (bumping `rust2-std` ABI/version if `abi.txt` changes), `loom` borrow/ref models, and every binding's differential suite green; record before/after `just ffi bench` and `just ffi count` measurements in `bench/ffi/README.md`.
