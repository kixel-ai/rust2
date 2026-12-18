# [M] Isolate the VM dependency drop refusal from native linking

## Goal

The Windows native success build and the MIR VM agree on dependency drops. The unsupported destructor still fails before execution with its dependency span.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Split the dependency fixture inputs by mode so MSVC cannot pull an unresolved foreign call into the success executable.

Inspect the MSVC link of `dependency_drop` in `nightly/driver/vm/tests/tiers.rs` and confirm which object brings in `dep::Bad::drop`. Build the success dependency without the refusal-only item and a separate MIR-bearing dependency with it. Pass each consumer the matching rlib. Run the native success executable and compare its drop behavior with `tier=mir`. Require the refusal to identify the foreign ABI call in `dep.rs` with zero outcomes. Keep the unresolved call real.

## Hosts

- windows - exercise the native MSVC toolchain and test processes

## Related

- [Restore Windows driver coverage](/quest/m0/windows-driver-tests/README.md) - verifies all four fixes together
