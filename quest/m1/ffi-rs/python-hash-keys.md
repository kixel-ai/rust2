# [M] Cross Python's non-native-key hash collections as sets and dicts of a hashable key wrapper

## Goal

A `HashSet<K>` or `HashMap<K, V>` whose key Python cannot hash with Rust's `Eq` (a record, a data enum, or a tuple holding one) crosses as a `set` or `dict` keyed by a hashable `rust2_std` key wrapper instead of the list in Rust's iteration order that [PR #1636](https://github.com/kixel-ai/rust2/pull/1636) compares as an O(n²) unordered multiset. Lookup, membership, and a record's `==` over such a field become Python's own O(n) set and dict operations, and the binding stays lossless per [AGENTS.md](/AGENTS.md): every key Rust holds crosses and returns exactly, and a key is checked once, when it converts into the wrapper.

Non-goals: Kotlin's list representation and its O(n) `HashSet`-of-wrapper comparison from [PR #1636](https://github.com/kixel-ai/rust2/pull/1636), `BTreeMap`/`BTreeSet` (ordered lists), making Python records themselves hashable, and routing hashing through Rust's `_hash` export per key.

## Plan

Decided 2026-12-12 (maintainer, `/quest-iterate` on [PR #1636](https://github.com/kixel-ai/rust2/pull/1636), prompted by that PR's local `quest review` reviewer suggesting a non-native-key wrapper over the O(n²) list comparison): ✅ plan a hashable key wrapper for Python in `m1` (rejected: keeping lists permanently). This reverses the 2026-12-08 decision in the deleted `quest/m2/ffi-hash-collection-eq.md` that ruled out changing [PR #1519](https://github.com/kixel-ai/rust2/pull/1519)'s list representation.

- Add `Key[T]` to `rust2_std` (`ffi/runtime/std.py`): an immutable, `__slots__` wrapper built by `Key(value)`, which takes a deep frozen snapshot of the record, data variant, or tuple at conversion, so mutating the caller's record later cannot change a key inside a set or dict. Its `__eq__` is the binding's record `==` over the snapshot, and its `__hash__` hashes the same snapshot in Python, so equal keys hash alike. `key.clone()` returns a new `T`, an explicit copy per AGENTS.md's no-implicit-cloning rule. It follows the check-at-conversion pattern of Python's `Str`, `Scalar`, and `NonZero` ([PR #1518](https://github.com/kixel-ai/rust2/pull/1518)).
- Python's native equality and hashing already match Rust's `Eq` for a fieldless enum (`enum.Enum` identity) and for a tuple of native keys, so `abi::native_key`'s Python call (`ffi/src/python.rs`) admits those keys as plain `set`/`dict` keys with no wrapper. Every other key crosses as `Key[T]`: returned as `set[Key[T]]` or `dict[Key[T], V]`, and taken as any `AbstractSet`/`Mapping` of `Key[T]`, annotated so in the `.pyi`. A plain `T` where a `Key[T]` is expected raises `TypeError` at conversion, before Rust runs.
- Delete the Python `_hashset`/`_hashmap` list-comparison helpers and their `Unordered` uses that no collection reaches any more; keep the shared `Unordered` shape only where Kotlin still needs it.
- Test in `ffi/tests/api.py` against the existing `Grid` fixture and `same_grid`: membership and lookup by a fresh `Key`, a mutated source record leaving the key unchanged, round trips of every nesting `Grid` holds, a plain record passed where `Key` is required raising `TypeError`, and pyright strict on the regenerated stubs. Update `ffi/README.md`'s Python section and the surface snapshots.

## Required

- [Split direct-FFI backends](/quest/m1/ffi-split/direct-bindings.md) - lands this in the standalone `rust2-py` crate rather than the monolith

## Related

- [Python Ref/RefMut](/quest/m1/ffi-native-surfaces/python.md) - also reshapes the Python surface in `rust2-py`
