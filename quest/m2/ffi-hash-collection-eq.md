# [S] Compare non-native-key hash collection fields order-independently in Python and Kotlin

## Goal

Make Python and Kotlin record and data-enum equality (and Kotlin `hashCode`) compare non-native-key `HashMap` and `HashSet` list fields (including nested ones) order-independently without changing [#1519](https://github.com/kixel-ai/rust2/pull/1519)'s list representation, verified with explicit entry-permutation tests across bindings. Non-goals: changing the list representation of non-native-key hash collections, routing Python/Kotlin record equality through FFI `PartialEq`, or making Python records without `Hash` hashable.

## Plan

Decided 2026-12-08 (maintainer, `/quest-import` on [#1538](https://github.com/kixel-ai/rust2/issues/1538)):
- ✅ Plan in `m2` (`[S]`) to fix the semantic mismatch without breaking the generated API surface (rejected: closing and accepting positional comparison).
- ✅ Keep `ffi/README.md`'s binding-side field comparison in Python and Kotlin, comparing non-native-key `HashMap`/`HashSet` list fields (including nested containers) as unordered multisets and computing an order-independent `hashCode` in Kotlin while leaving Python records without `Hash` unhashable (rejected: routing `PartialEq`/`Hash` records in Python and Kotlin through Rust's `_eq`/`_hash`, which adds an FFI crossing per `==`/`hashCode` and splits records with `PartialEq` from records without).

Root cause (from [#1519](https://github.com/kixel-ai/rust2/pull/1519)):

- Since [#1519](https://github.com/kixel-ai/rust2/pull/1519), `HashMap`/`HashSet` with scalar or (outside Swift) `String` keys cross as native maps/sets, while non-native keys (records, enums, tuples) cross as lists of pairs/items in Rust's randomized `RandomState` iteration order.
- Python (`ffi/src/python.rs:3089-3163`, `record_class`) and Kotlin (`ffi/src/kotlin.rs:773-791, 2189-2192, 2510-2512`, `data class` / `Self::contents`) compare records and data-enum variants in the binding positionally, so two Rust-equal records holding a non-native-key `HashMap`/`HashSet` can compare unequal (and hash differently in Kotlin) when Rust iterates them in different orders.

Implementation:

- Track types that contain a non-native-key `HashMap` or `HashSet` (directly or nested inside `Option`, `Result`, `Vec`, `Tuple`, `Record`, or `Enum`) in `ffi/src/python.rs` and `ffi/src/kotlin.rs`, leaving ordered collections (`Vec`, `BTreeMap`, `BTreeSet`, `VecDeque`, arrays) and native-key `dict`/`set`/`Map`/`Set` on their existing comparators.
- Emit type-directed unordered entry comparison in Python (`__eq__`, preserving IEEE float / NaN and buffer `_same` semantics and keeping records unhashable) and in Kotlin (`equals` and order-independent `hashCode`, e.g., commutative sum/XOR over per-entry hashes so equal maps/sets always produce equal `hashCode`s).
- Add records (and a nested case) holding both a native-key and a record-key `HashMap`/`HashSet` to `ffi/fixtures/api`, and test explicit entry permutations (not relying on Rust iteration order), changed map values, set member mismatches, order-sensitive `Vec` controls, and Kotlin `hashCode` agreement across permutations.

## Closes

- [#1538](https://github.com/kixel-ai/rust2/issues/1538)
