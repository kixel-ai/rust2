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
- ✅ Closed [kixel-ai/rust2#1282](https://github.com/kixel-ai/rust2/pull/1282) and [kixel-ai/rust2#1314](https://github.com/kixel-ai/rust2/issues/1314), and split the pre-existing `borrow_arc` `!Sync`-lender future soundness bug uncovered during #1282 into [ffi-future-nonsync-lender](/quest/m0/ffi-future-nonsync-lender.md).
- ✅ Have the spike evaluate `!Sync` shared borrowing structs (`Iter<'a>`, `Guard<'a>`) across exclusive-lock `Send` analysis, scoped callbacks (`with_iter`), and compile-time refusal so the zero-refusal trade-off is settled with evidence before implementation.

Decided 2026-12-04 (maintainer, on the [spike](/bench/ffi/refs.md) in [kixel-ai/rust2#1322](https://github.com/kixel-ai/rust2/pull/1322#issuecomment-7415673950)):

- ✅ `Ref<T>` / `RefMut<T>` are values over type-stable lender nodes (rejected: handles like today's lent `Object`).
- ✅ Returned `&str`, `&[u8]`, and `&[T: Copy]` are strict `Ref`s that callers copy explicitly, keeping the "`Copy` only" automatic-copy rule above (rejected: copying them into native strings, bytes, or arrays).
- ✅ Borrowing structs on a `Send + !Sync` lender are `Send` modulo the lender (rejected: scoped callbacks; refusal).
- ✅ One three-word C `std_ref` for every borrowed parameter and receiver, owned handles passing a null lender (rejected: a `_ref` entry point per method).
- ✅ Nodes replace `Object::lent`, `Lender`, and `Object::lender_local` outright, since rust2-std has no real users yet; version and ABI follow the crate's rule (rejected: both lending paths under ABI 1).
- ✅ The spike's Rust-side measurement and rs.md projection suffice (rejected: per-binding iterator programs first).
- ✅ mut-containers borrows through `RefMut` and requires references; value-gaps keeps write-back for records' non-escaping `&mut self` (rejected: separate container borrow machinery).
