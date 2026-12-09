# [L] Spike hybrid mir-vm calling native libdeps_3p.so and in-process MIR-to-Cranelift JIT

## Goal

Evaluate two opt-in execution accelerators inside `driver/vm` to break the two structural ceilings of a pure-Rust bytecode MIR VM: (1) calling pre-compiled native `libdeps_3p.so` symbols via `dlsym` at crate boundaries so `driver/vm` can run tests that touch `unsafe`, FFI, `tokio`, `kuic`, or unshimmed `std` without hand-writing 50+ ecosystem shims, and (2) lowering `mir_built` directly to native machine code via in-process `cranelift-jit` so compute-heavy test suites (`kla` model checking, proptest, codec loops) run at native speed instead of 20x to 100x slower bytecode interpretation.

Non-goals: weakening default `--yolo` / `--mir` static refusal (pure Tier 0/1 stays zero-`unsafe` and refuses unshimmed `unsafe`/FFI at compile time unless the caller opts into the hybrid native lane); duplicating `rustc_codegen_cranelift` for full release builds.

## Plan

Settled 2026-12-09 (maintainer, `/quest-plan`): ✅ add this moonshot spike to `mir-vm` rather than ruling out hybrid native `.so` calls or direct MIR-to-Cranelift JIT without measuring (rejected: keeping `driver/vm` strictly pure-bytecode-only without testing the native boundary).

- **Track 1: Opt-in hybrid `driver/vm` -> native `libdeps_3p.so` FFI boundary (`--hybrid-native`):**
  - Today `driver/vm` must manually shim every `std` and ecosystem crate (`hashbrown`, `bytes`, `Mutex`, `siphasher`) and refuses any test reaching `unsafe`, syscalls, or `tokio`.
  - Prototype calling pre-compiled native `libdeps_3p.so` (from [test-linking](/quest/m1/vango/test-linking.md)) via `dlsym` for leaf/third-party symbols whose ABI layout matches `rustc_abi` (using `tcx.layout_of` and `fn_abi_of_instance` directly from the running `rustc_driver` `TyCtxt`, guaranteeing 100% ABI parity with stock `rustc`).
  - Keep the hybrid lane explicitly opt-in (`--hybrid-native`, printed as `tier=hybrid-yolo` / `tier=hybrid-mir`) since crossing into native `unsafe` code trades away the generational-arena zero-UB guarantee inside native callees, while still trapping invalid references inside interpreted workspace code.
  - Measure how many previously refused `moq-net` (`--features async`), `kla` (5 threaded tests), and `rust2-ffi` tests become runnable without adding manual shims.
- **Track 2: In-process `mir_built` -> `cranelift-jit` native execution:**
  - Prototype lowering flat `.r2ir` / `mir_built` bodies directly into `cranelift-jit` in memory (skipping LLVM, object files, and linkers completely, while keeping optional bounds/move/epoch checks on `--yolo`).
  - Benchmark compile + execution CPU and retired instructions against the flat bytecode VM from [bytecode-and-std](/quest/m2/mir-vm/bytecode-and-std.md) and against [elf-splicing](/quest/m1/vango/elf-splicing.md) on:
    1. `codec-fixture` (1,000-varint loop = 613k MIR steps)
    2. `kla` (27 serial unit tests + heavy state-space BFS)
    3. `moq-net` pure codec and route algebra tests
- **Decision gate:** compare the measured compile + run CPU and maintenance complexity against `vango`'s [elf-splicing](/quest/m1/vango/elf-splicing.md) (which runs 100% native code on stock `rustc`) and flat bytecode `.r2ir`; record the adopt/drop verdict in [bench/build/README.md](/bench/build/README.md).

## Required

- [Build driver/vm crate and safe generational-arena MIR VM](/quest/m2/mir-vm/vm-core.md) - provides the `driver/vm` crate and `rustc_driver` MIR pipeline
- [Lower MIR to flat bytecode, pass kla and moq-net pure tests, and benchmark CPU](/quest/m2/mir-vm/bytecode-and-std.md) - provides the flat bytecode baseline and `kla`/`moq-net` benchmark harness to beat

## Related

- [Single-binary test linking, coalescing, and pre-linked deps in vango](/quest/m1/vango/test-linking.md) - builds the cached `libdeps_3p.so` that Track 1 calls into
- [ELF CGU and surgical overlay splicing and early cutoff in vango](/quest/m1/vango/elf-splicing.md) - competing stock-`rustc` native fast-edit path to benchmark against
