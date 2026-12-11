# [S] Publish rust2-collections for moq-net

## Goal

`rust2-collections` (`lite/collections`) publishes to crates.io from the `release` branch, as `kla` does (`kla.yml`, the freeze in `sh/frozen.py`, and `just cut`'s version preview), so `moq-net` can depend on it and cut the 29.1% of its LLVM IR that `alloc::btree` and `hashbrown` take (`moq-dev/moq#11224`).

## Plan

- Mirror `kla`'s release path: a publish workflow on `release` pushes, the crate in `sh/frozen.py`'s and `sh/cut.py`'s lists, and a first version above `0.0.0`.
- Measure `moq-net`'s dev build with and without it, as `lite/collections/bench/ffi.py` does for `rust2-ffi`, and report on `moq-dev/moq#11224`.

## Waiting

- Maintainer: moq's quest for `moq-dev/moq#11224` dropped its dev-only `DevBTreeMap`/`DevHashMap`, keeping only the erased spawn. Publish `rust2-collections` for `moq-net` anyway?
  - Publish (Recommended) - rust2-ffi's dev build fell 7.4% with it and `moq-net` spends a larger share in maps; publishing costs one workflow
  - Keep it in rust2 - rust2-ffi alone uses it until moq asks

## Related

- [rust-lite](/quest/m2/rust-lite/README.md) - the epic whose collections this ships
