//! `BTreeMap`, `BTreeSet`, `HashMap`, and `HashSet` that a debug build compiles once.
//!
//! A `std::collections` map is monomorphized, and code-generated, for every key and value
//! type a crate uses it with. Under `debug_assertions` this crate's root names the
//! [`erased`] collections instead: each boxes its keys and values and drives one shared
//! B-tree or hash table through function pointers, so a crate with dozens of map types
//! compiles each map's code once. Without `debug_assertions`, as in `--release`, the root
//! re-exports `std::collections`' own types, at no cost.
//!
//! Use the root's names in place of `std::collections`' (`use rust2_collections::BTreeMap;`).
//! The erased types keep `std`'s method signatures, iteration order (a B-tree's), and the
//! comparisons, clones, and drops their operations make, but implement a subset of the
//! API: a method they lack fails a debug build, never a release one.
//!
//! A hash map stores each key's hash beside it, so it hashes a key once, on insertion,
//! rather than again on every resize.

#![forbid(unsafe_op_in_unsafe_fn)]

pub mod erased;
mod raw;
#[cfg(feature = "serde")]
mod serde;

#[cfg(debug_assertions)]
pub use erased::{BTreeMap, BTreeSet, HashMap, HashSet, btree_map, btree_set, hash_map, hash_set};
#[cfg(not(debug_assertions))]
pub use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, btree_map, btree_set, hash_map, hash_set};
