# [M] Spike runtime-checked Ref, RefMut, and lazy iterators

## Goal

Prove a sound, low-refusal design for runtime-checked `Ref<T>` (`&T`), `RefMut<T>` (`&mut T`), and lazy borrowing iterators (`next()` yielding `Ref<Item>` / `RefMut<Item>` with epoch invalidation) across `rust2-ffi`'s bindings, measure its overhead against [bench/ffi/rs.md](/bench/ffi/rs.md), and settle the remaining ABI and cross-language decisions in a written spike report before implementation starts.

Non-goals: shipping production generator changes across all bindings in the spike PR, MIR purity proofs, or ergonomic native-primitive workarounds.

## Plan

Prototype the core runtime and ABI design and write the spike report to `bench/ffi/refs.md`, resolving five concrete questions with evidence:

1. **Epoch-checked `Ref<T>` and `RefMut<T>` soundness:**
   - Generalize `Object::lent`'s `Lender + epoch` model in `ffi/runtime/std/lib.rs` to bare `&'a T` and `&'a mut T` for any exported `T` (objects, records, enums, slices/strings, containers, `!Clone` types) and multi-argument borrows (`fn pick<'a>(&'a A, &'a B) -> &'a C`).
   - Verify NLL-style invalidation for `RefMut<T>` (direct `&self` or `&mut self` on a lender invalidates live `RefMut`s with `Status::Outlived`; calls *through* `RefMut<T>` lock the lender exclusively for the single call without invalidating `RefMut<T>`).
   - Confirm zero leaked borrow locks in GC languages and zero `!Sync` thread-homing issues across Go/Dart/Node thread hops for bare `Ref<T>` / `RefMut<T>`.
2. **Signature and `Copy` boundary across languages:**
   - Specify where `Ref<T>` / `RefMut<T>` is required explicitly in parameters and returns vs where a target language natively expresses borrows (e.g., C++ `const T&`, Swift `borrowing T`), how `.clone()` and `.as_ref()` / `.as_mut()` work, and which `Copy` types auto-copy as a proven optimization (never auto-cloning `!Copy` types).
3. **Lazy iterators on top of `Ref<T>` / `RefMut<T>`:**
   - Validate `next()` storing/updating the yielded item and bumping the iterator's epoch on each step so `Ref<Item>` / `RefMut<Item>` invalidates cleanly on the next call, covering `Item = &T`, `&mut T`, `&NonClone`, `Guard<'a>`, `()`, `Option<T>`, and `Result<T, E>` without synthesized `collect()`.
4. **Borrowing structs on `Send + !Sync` sources (`Iter<'a>`, `Guard<'a>`):**
   - Unlike bare references, a heap-stored borrowing struct holds `&'a Source` between calls and may run `Drop` on it. Compare and benchmark three sound designs:
     - (a) Exclusive-lock `Send` analysis: lock `!Sync` lenders exclusively when rustc's field walk proves the struct has no other `!Send` fields, making cross-thread movement sound in Go/Dart/Node without `BORROW_HOMES`.
     - (b) Scoped callbacks (`with_iter` / stack-scoped borrow).
     - (c) Compile-time refusal with a source span.
   - Recommend the cleanest zero-refusal option and document any remaining refusals.
5. **Reconciliation with `ffi-rs`:**
   - Show how `RefMut<T>` unifies or supersedes the standalone `&mut` container handles planned in [mut-containers](/quest/m1/ffi-rs/mut-containers.md) and the `&mut self` record/enum write-back in [value-gaps](/quest/m1/ffi-rs/value-gaps.md), and confirm whether `Ref<T>` / `RefMut<T>` fit within `rust2-std` ABI 1 or warrant ABI 2.

End the spike PR with concrete recommendations and open design picks in `## Waiting` so the follow-up implementation quests start with settled decisions.

## Related

- [Mutable containers](/quest/m1/ffi-rs/mut-containers.md) - overlaps directly with `RefMut<T>`
- [Value gaps](/quest/m1/ffi-rs/value-gaps.md) - overlaps with `&mut self` on records/enums and `Option`/`Result` items
- [#1173](https://github.com/kixel-ai/rust2/issues/1173) - iterator laziness issue closed once the iterator quest lands
