# Eliminate C-ABI double-marshalling, close wrapper gaps, and fix binding runtime bottlenecks

## Goal

Eliminate C-ABI double-marshalling in Rust-linked bindings (`rust2-py` and `rust2-kt`, alongside `rust2-node`), close remaining check-once Rust-type wrapper gaps (C++23, Go), and fix the measured `ffi/std` and per-binding runtime performance bottlenecks across `rust2-ffi` before `moq` locks v1.

Non-goals: proving or using MIR effect facts (landed; see `ffi/c/src/abi/class.rs`), duplicating already-planned `std_ref` migration ([ffi-native-surfaces](https://github.com/kixel-ai/rust2/blob/b559985fb/quest/m1/ffi-native-surfaces/README.md)), redoing the landed native Node-API rewrite ([kixel-ai/rust2#2071](https://github.com/kixel-ai/rust2/pull/2071); its remaining `track.info()` cost is [accepted](/bench/ffi/README.md#against-the-previous-addon)), reusable mutable containers ([mut-containers](/quest/m1/ffi-rs/mut-containers.md)), or replacing flat value-typed records/arrays with opaque handle wrappers where [bench/ffi/rs.md](/bench/ffi/rs.md) shows native copies win.
