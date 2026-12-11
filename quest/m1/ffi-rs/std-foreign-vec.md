# [M] Cross another library's std.Vec through its owner

## Goal

A `std.Vec` another rust2 library made, passed into this library's function, stays opaque. Its growth, reallocation, and drop dispatch through its owner's vtable, as a foreign `Bytes` already does, so it never reaches this library's allocator.

## Plan

- `ffi/runtime/std/lib.rs`'s owner header and `Vtable` carry `Bytes` today (`free`, `share`, `view`). Extend them for the container handles [mutable containers](/quest/m1/ffi-rs/mut-containers.md) defines: `reserve`, `push`/extend, and `free`. If this lands before ABI 2 (`0.2.0`) cuts to `release`, fold it into ABI 2 with no extra ABI bump; otherwise bump `ABI` for the next line.
- The own-library path stays one pointer comparison.
- Test with a stand-in second library, as `ffi/tests/owner.rs` does, and in [the two-export tests](/quest/m1/ffi-rs/std-two-exports.md).

Decided 2026-11-30 (maintainer, /quest-run):

- ✅ Name the runtime crate `rust2-std`, and name its binding packages and namespace after it (`@rust2/std`, `Rust2Std`, `std.Bytes`), keeping `rs.` only as a short alias where `std` clashes, such as C++'s `std` namespace (rejected: `rust2-code`; keep `rust2-rs`; rename the Rust crate only).

## Required

- [Mutable containers](/quest/m1/ffi-rs/mut-containers.md) - defines the `std.Vec` handle
