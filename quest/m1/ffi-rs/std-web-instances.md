# [L] Cross std values between two exports' WebAssembly instances

## Goal

On the web, two rust2 families in one page are separate WebAssembly instances, whose pointers, owners, and function-table indices mean nothing to each other. A `std.Bytes` or other `std` value one family's instance returns still passes into the other family's functions. The `@rust2/std` binding keeps each value's source instance, copies into the destination's linear memory when the instances differ, and leaves the drop to the source.

## Plan

- Track the source instance on each `std` value in `@rust2/std`. A crossing within one instance stays zero-copy.
- A `std.Bytes` already keeps the runtime that lent it, its `Lender`, and `bytesRead` throws when another runtime reads a lent one (`ffi/runtime/std.ts`): replace that throw with the copy into the destination's memory.
- Test byte equality across two instances, and check that the source dropped its buffer.

Decided 2026-11-30 (maintainer, /quest-run):

- ✅ Name the runtime crate `rust2-std`, and name its binding packages and namespace after it (`@rust2/std`, `Rust2Std`, `std.Bytes`), keeping `rs.` only as a short alias where `std` clashes, such as C++'s `std` namespace (rejected: `rust2-code`; keep `rust2-rs`; rename the Rust crate only).
