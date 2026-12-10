# [M] Dev-erased BTreeMap and HashMap crate and rust2-ffi adoption

## Goal

Ship a small reusable crate providing `BTreeMap`, `BTreeSet`, `HashMap`, and `HashSet` that compile against a single monomorphized type-erased core (`Ord` / `Hash`+`Eq` vtables) under `cfg(debug_assertions)` (or an explicit `vango` `--cfg`) and type-alias `std::collections` in release builds, prove semantic equivalence with differential tests against `std::collections`, and evaluate/adopt it in `rust2-ffi` only if combined compile + generation/test-run retired instructions drop.

## Plan

- **Profile selection (no Cargo feature)**: Cargo features do not vary by profile and unify across the dependency graph, so a `dev-erased` feature would leak vtable-dispatched maps into `--release` binaries. Select the erased core via `cfg(debug_assertions)` (or a `vango`-supplied `--cfg`), keeping release builds zero-cost `std::collections` automatically with no per-command flags.
- **API & lifetime fidelity**: `rust2-ffi` uses borrowed lookups like `get(&str)` on `String` keys (`ffi/src/python.rs:593`), non-`'static` keys/values (`BTreeSet<&'a str>`, `BTreeMap<String, Entry<'a>>`), and custom hashers (`FxHashMap<K, V>`). Therefore:
  - Match `std`'s borrowed-lookup signature: `K: Borrow<Q>` with `Q: ?Sized` (plus `Ord` / `Hash + Eq` as required), using type-erased pointers + comparator/hasher callbacks rather than `&dyn Any` (which requires `'static`).
  - Support the `S = RandomState` hasher parameter on `HashMap`/`HashSet`, plus `entry`, `range`, `iter`/`iter_mut`, `pop_first`/`pop_last`, `drain`, `Clone`, `Debug`, `PartialEq`, `Eq`, `FromIterator`, `IntoIterator`.
  - Differential tests verify exact ordering/drop/panic semantics for `BTreeMap`/`BTreeSet` and set/map-entry equivalence for `HashMap`/`HashSet` (not `RandomState` iteration order).
- **End-to-end CPU measurement**: the 35-type `DevBTreeMap` prototype cut compile instructions **-67.8% (3.1×)** at `opt=0` (`5.40G -> 1.74G`; **-73.5%** w/ `panic=abort`) and **-83.3% (6.0×)** at `opt=1` (`36.49G -> 6.11G`). Because `Cargo.toml` currently compiles `rust2-ffi` at `opt-level = 3` in dev (tracked in `#1550`), measure **both** `rust2-ffi` compile instructions and its dev generation/test-run instructions (excluding `opt-level = 3` packages if dynamic dispatch costs more test-run CPU than compile CPU saved), and record `moq-net` adoption follow-up in `moq-dev/moq#11224`.
