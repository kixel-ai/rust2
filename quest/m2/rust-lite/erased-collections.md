# [M] Dev-erased BTreeMap and HashMap crate and rust2-ffi adoption

## Goal

Ship a small reusable crate providing `BTreeMap`, `BTreeSet`, `HashMap`, and `HashSet` that compile against a single monomorphized type-erased core (`Ord` / `Hash`+`Eq` vtables) when a `dev-erased` feature is enabled and type-alias `std::collections` in release builds, prove exact semantic equivalence (iteration order, drop order, borrowed lookups, panics) with differential tests against `std::collections`, and adopt it in `rust2-ffi` with measured retired-instruction savings.

## Plan

- Static audit & `-Zdump-mono-stats` from the 2026-12-09 spike:
  - `rust2/ffi` contains **383** `BTreeMap`/`BTreeSet` sites and **149** `HashMap`/`HashSet` sites.
  - `moq-net` spends **29.1%** of its LLVM IR in `alloc::btree` (`22.4%`, `do_merge` 78× at `opt=0`, 260× at `opt=1`) + `hashbrown` (`6.7%`).
  - The 35-type `DevBTreeMap` prototype cut retired compile instructions by **-67.8% (3.1×)** at `opt-level=0` (`5.40G -> 1.74G`; **-73.5% / 3.8×** with `panic=abort`) and **-83.3% (6.0×)** at `opt-level=1` (`36.49G -> 6.11G`).
- Support the full subset `rust2-ffi` and `moq-net` use (`get`/`remove` with borrowed `Q: Borrow<K>`, `entry`, `range`, `iter`/`iter_mut`, `pop_first`/`pop_last`, `drain`, `Clone`, `Debug`, `PartialEq`, `Eq`, `FromIterator`, `IntoIterator`) without extra runtime allocations on read lookups (`&dyn Any` / comparator callback).
- Measure `rust2-ffi` clean and warm rebuild retired instructions before and after adoption (coordinating with `#1550` on `rust2-ffi`'s dev `opt-level`), and record the `moq-net` adoption follow-up in `moq-dev/moq#11224`.
