# Runtime-checked references and lazy iterators in rust2-ffi

## Goal

Design and ship first-class runtime-checked `Ref<T>` (`&T`) and `RefMut<T>` (`&mut T`) wrappers in [rust2-ffi](/ffi/README.md) (never auto-cloning; automatic copying for `Copy` types only as an optimization; explicit `.clone()` as in Rust), and build lazy borrowing iterators on top (`next()` moving owned items out by value and yielding `Ref<Item>` / `RefMut<Item>` tied to each item's own lender lifetime for borrowed items, with no synthesized `collect()`) before `moq` locks v1.

Non-goals: approximating Rust reference semantics with lossy native primitives, MIR purity proofs for eager `Vec` collection, or synthesized `collect()` methods on iterators.

## Plan

Attempted pull-handle iterator work in [kixel-ai/rust2#1282](https://github.com/kixel-ai/rust2/pull/1282) stalled across 15+ review rounds and three `/quest-advice` cycles because returned iterators were forced to invent runtime borrowing, item-loan, `!Sync` thread-affinity, and named-vs-erased type classification on top of an exporter that otherwise handles references by ad-hoc cloning, `Object::lent`, or refusal.

Decided 2026-12-03 (maintainer, `/quest-plan` in rust2):

- ✅ Spike-first epic in `m1` for first-class `Ref<T>` / `RefMut<T>` wrappers and lazy iterators built on top, superseding the 2026-12-01 Hybrid plan in `quest/m1/ffi-iterator-laziness.md` (rejected: push-based `for_each` + `collect()`; keeping PR #1282's pull handles and planning auto-closing wrappers; implementing `Ref<T>`/`RefMut<T>` directly without a spike; drop).
- ✅ Require explicit `Ref<T>` (for `&T`) and `RefMut<T>` (for `&mut T`) instead of union/implicit-clone hacks, varying only where a target language natively expresses borrows; never implicitly `.clone()`, keeping automatic copying only as an optimization for `Copy` types, with callers calling `.clone()` explicitly as in Rust.
- ✅ Build lazy returned iterators on top of `Ref<T>` / `RefMut<T>` (`next()` moving owned items out by value and returning `Ref<Item>` / `RefMut<Item>` tied to each item's own lender lifetime for borrowed items, matching Rust's non-lending `Iterator` semantics), without synthesizing `collect()`.
- ✅ Update [AGENTS.md](/AGENTS.md) to state the priority order (safety, exact semantics, and avoiding refusals first, performance second, ergonomics third, since callers are largely agents) and the generic rule to use runtime wrappers for Rust types and behavior other languages cannot express natively.
- ✅ Closed [kixel-ai/rust2#1282](https://github.com/kixel-ai/rust2/pull/1282) and [kixel-ai/rust2#1314](https://github.com/kixel-ai/rust2/issues/1314), and split the pre-existing `borrow_arc` `!Sync`-lender future soundness bug uncovered during #1282 into [its own fix](https://github.com/kixel-ai/rust2/pull/1320).
- ✅ Have the spike evaluate `!Sync` shared borrowing structs (`Iter<'a>`, `Guard<'a>`) across exclusive-lock `Send` analysis, scoped callbacks (`with_iter`), and compile-time refusal so the zero-refusal trade-off is settled with evidence before implementation.

Decided 2026-12-04 (maintainer, on the [spike](/bench/ffi/refs.md) in [kixel-ai/rust2#1322](https://github.com/kixel-ai/rust2/pull/1322#issuecomment-7415673950)):

- ✅ `Ref<T>` / `RefMut<T>` are values over type-stable lender nodes (rejected: handles like today's lent `Object`).
- ✅ Returned `&str`, `&[u8]`, and `&[T: Copy]` are strict `Ref`s that callers copy explicitly, keeping the "`Copy` only" automatic-copy rule above (rejected: copying them into native strings, bytes, or arrays).
- ✅ Borrowing structs on a `Send + !Sync` lender are `Send` modulo the lender (rejected: scoped callbacks; refusal). Superseded by round 2's Rust's own `Send` below.
- ✅ One C `std_ref` for every borrowed parameter and receiver, owned handles passing a null lender (rejected: a `_ref` entry point per method). Round 2 makes it four words.
- ✅ Nodes replace `Object::lent`, `Lender`, and `Object::lender_local` outright, since rust2-std has no real users yet; version and ABI follow the crate's rule (rejected: both lending paths under ABI 1).
- ✅ The spike's Rust-side measurement and rs.md projection suffice (rejected: per-binding iterator programs first).
- ✅ mut-containers borrows through `RefMut` and requires references; value-gaps keeps write-back for records' non-escaping `&mut self` (rejected: separate container borrow machinery).

Decided 2026-12-04, round 2 (maintainer, [kixel-ai/rust2#1322](https://github.com/kixel-ai/rust2/pull/1322#issuecomment-7421236525) and its [addendum](https://github.com/kixel-ai/rust2/pull/1322#issuecomment-7421239740)):

- ✅ A borrowing struct with drop glue lends its items through its life lock: shared for a `Sync` referent and on one thread or exclusively otherwise, closing it neither bumps the root's epoch nor clears `LENT_MUT`, and the fallback to the root is atomic with its close, which round 3 moves to the counted hold's release (rejected: refusing such structs; a loud runtime limit).
- ✅ One uniform four-word `std_ref` (`ptr`, `len`, `node`, `epoch_and_kind`) with one epoch bumped on invalidation and node reuse (51 bits, beside the count of uses in progress, so entering a loan and ending it stay one CAS), and join nodes reclaimed under atomic ownership or a refcount (rejected: a separate `std_slice_ref`; separate generation and epoch fields).
- ✅ Rust's own `Send` for every borrowing struct, superseding round 1's `Send` modulo the lender; a `!Send` one lives on its home thread through `_homed` dispatch (rejected: `Send` modulo the lender; MIR provenance; a std-iterator list).
- ✅ Automatic copying stays for sized `Copy + 'static` types only, documenting address identity as its one observable difference; a `Copy` type holding a borrow is a `Ref` (rejected: a strict `Ref` for every borrow).
- ✅ `&T` / `&mut T` parameters take strictly `Ref<T>` / `RefMut<T>` in every binding via `.as_ref()` / `.as_mut()` and `std.Str.as_ref()`, while owned `T`, `Ref<T>`, and `RefMut<T>` receivers auto-ref (rejected: TS/Python unions, Go/Dart interfaces, Kotlin/Swift/C# overloads). Superseded for owned object handles on 2026-12-04 by [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md) below (Go still keeps concrete `Ref[T]` / `RefMut[T]` parameters; round 3's strict `.as_ref()` / `.as_mut()` rule stays unchanged for all value types).

Decided 2026-12-04, round 3 (maintainer, [kixel-ai/rust2#1322](https://github.com/kixel-ai/rust2/pull/1322#issuecomment-7421616851)):

- ✅ A `&T` / `&mut T` parameter of a record, bytes, or a list is a strict `Ref<T>` / `RefMut<T>` too: `.as_ref()` / `.as_mut()` copies the native value once into a Rust-owned value with a node, reusable across calls, which the caller frees; a returned `Ref` passes on with no copy, and `&mut` mutates the Rust-side value with no implicit write-back (rejected: passing native values directly with copy-in and write-back).
- ✅ A `Ref` of a `!Sync` referent stays on the thread that made it, through `_homed` dispatch (rejected: provenance-based thread hops; refusal).
- ✅ A borrowing struct's hold is counted by the struct and each item with drop glue of its own, released after the last drops, so round 2's atomic fallback happens at the hold's release (rejected: refusing such items).
- ✅ `std.Str` gets a node like any owned handle, so a returned borrow of a `&str` parameter names it and fails with `Outlived` after release, superseding round 2's call-scoped null-lender `std_ref` for it (rejected: refusing such exports).

Decided 2026-12-04, round 4 (maintainer, [kixel-ai/rust2#1322](https://github.com/kixel-ai/rust2/pull/1322#issuecomment-7423749205)):

- ✅ A borrowing struct's hold is counted per lender, each item keeping only the lenders its own lifetimes name (rejected: one count per struct).
- ✅ A borrow with no lender of a `!Sync` value reuses one home node per thread, invalidated when that thread exits (rejected: unbounded per-`Ref` nodes).
- ✅ A list or record holding object handles converts by an explicit consuming conversion that moves each handle in; `.as_ref()` copies only values holding no handle (rejected: cloning `Clone` handles implicitly).
- ✅ A `Vec<&T>` converted from `Ref`s names the union of its elements' lenders under the borrowing-struct rules (rejected: refusing such conversions).
- ✅ The spike closes after one more review round: any further edge case becomes an open question in [references](/quest/m1/ffi-refs/references.md) for the implementation to settle against real code and differential tests, unless it shows the design unsound.

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`):

- ✅ **Per-language native surfaces layered in `m1` ([ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md)):** keep `rust2-std`'s uniform four-word `std_ref` C ABI and lender nodes unchanged, and keep round 3's strict Rust-owned `.as_ref()`/`.as_mut()` rule unconditionally for all value types (`record`, `Vec`, `Bytes`, `str`, `Copy` scalars), while superseding round 2's `.as_ref()`/`.as_mut()` rule for **owned object handles** so languages with a single-signature capability mechanism pass owned object handles directly to `&T`/`&mut T` parameters without wrapper boilerplate or `3^k` overloads (TS branded `Owned <: RefMut <: Ref`, C++23 implicit conversions to `rs::ref`/`rs::ref_mut`, C# implicit conversion operators, Swift 6.4 `~Copyable` protocols, Kotlin interfaces, Dart `abstract interface class`, Python `.pyi` unions; Go keeps concrete `Ref[T]`/`RefMut[T]` to stay off the heap), and adopting per-language scoped/iterator surfaces (C# `.NET 10` lock-free `ref struct` borrows under `#if NET` with Unity C# 9 preserved, Go `iter.Seq2[Item, error]` and `With*`, Python `Loan` context managers for resource-holding borrows, Kotlin `inline` `with*`, TS Rank-2 `ScopedRef` `with*`) before `moq` locks v1 (rejected: keeping strict `.as_ref()`/`.as_mut()` on owned object handles too; deferring per-language surfaces to `m2`).
