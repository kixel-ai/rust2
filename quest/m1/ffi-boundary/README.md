# Eliminate C-ABI double-marshalling, close wrapper gaps, and fix binding runtime bottlenecks

## Goal

Eliminate C-ABI double-marshalling in Rust-linked bindings (`rust2-py` and `rust2-kt`, alongside `rust2-node`), close remaining check-once Rust-type wrapper gaps (C++23, Go; sealing JS `std.Str` UTF-8 boundaries moved to [m0/web/trusted-utf8.md](/quest/m0/web/trusted-utf8.md)), generalize MIR effect proofs to remove conservative cross-thread/GIL/`@FastNative` pessimism, and fix the measured `ffi/std` and per-binding runtime performance bottlenecks across `rust2-ffi` before `moq` locks v1.

Non-goals: duplicating already-planned `std_ref` migration ([ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md)), the native Node-API rewrite ([node-native-api](/quest/m1/node-native-api.md)), reusable mutable containers ([mut-containers](/quest/m1/ffi-rs/mut-containers.md)), or replacing flat value-typed records/arrays with opaque handle wrappers where [bench/ffi/rs.md](/bench/ffi/rs.md) shows native copies win.
