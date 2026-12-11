# rust2-collections

`BTreeMap`, `BTreeSet`, `HashMap`, and `HashSet` that a debug build compiles once.

`std::collections` monomorphizes every map for each key and value type it holds, so a crate
with dozens of map types code-generates the B-tree and the hash table dozens of times in every
debug build. This crate's root names, under `debug_assertions`, type-erased collections that
box each key and value and drive one shared `std` B-tree, or one `hashbrown` table, through
function pointers. Without `debug_assertions`, as in `--release`, the root re-exports
`std::collections`' own types, so a release binary pays nothing.

```rust
use rust2_collections::{BTreeMap, HashMap, btree_map};
```

The choice is by `cfg(debug_assertions)`, never a Cargo feature: features unify across the
dependency graph and don't vary by profile, so one would leak the erased maps into release
builds. A package that wants `std`'s maps in a debug build sets
`[profile.dev.package.rust2-collections] debug-assertions = false`.

## Semantics

The erased types keep `std`'s signatures, including borrowed lookups (`get(&str)` on `String`
keys), non-`'static` keys and values, custom `BuildHasher`s, and `std`'s variance and
`Send`, `Sync`, and `UnwindSafe`. They implement the subset of the API that consumers use; a
method they lack fails the debug build, never a release one. [`erased`](src/erased/mod.rs) is
always compiled, so its tests run in both profiles.

- **B-trees** are `std`'s own B-tree over erased keys, so every comparison, clone, and drop
  happens in the order `std`'s makes it, including after a panic in any of them.
  [tests/btree.rs](tests/btree.rs) checks this against `std` over random operation
  sequences, with a panic injected at every call.
- **Hash maps** keep each key's hash beside it, so a key is hashed once, on insertion, rather
  than again on each resize, and iterate in their own order. [tests/hash.rs](tests/hash.rs)
  checks their results and contents against `std`'s.
- `just lite miri` runs every test under Miri, including zero-sized and over-aligned types.

The `serde` feature reads and writes the erased types in `std`'s data model.

## Measurement

[bench/ffi.py](bench/ffi.py) builds rust2-ffi, which names its maps through this crate, with
the erased maps and with `std`'s from the same source, and exports the api fixture with each.
rust2-ffi's dev profile builds it at `opt-level = 3` (the root `Cargo.toml`). Five
alternating rounds on x86_64 Linux, in billions of user-space instructions:

| variant | rust2-ffi build | api export |
|---|---|---|
| `std` | 489.3 (489.3 to 489.4) | 12.43 (12.43 to 12.49) |
| erased | 453.0 (452.9 to 453.0) | 12.19 (12.19 to 12.24) |
| change | -7.4% | -2.0% |

The cut is the B-tree and hash table code no longer generated per key and value type in a
50,000-line crate; how much of the remaining build its maps still account for was not
profiled. The export is no
slower: it spends its time in the fixture's check and in generation more than in map lookups,
and the binary's text is 1.1% smaller (24.46 MB, from 24.74). No profile located the export's
2%.
