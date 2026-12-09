# [M] Build driver/vm crate and safe generational-arena MIR VM

## Goal

Ship `driver/vm` (`rust2-vm`, library + CLI binary) in the nightly workspace with a zero-`unsafe` generational slot-arena MIR VM, Tier 0 (`--yolo`, no-borrowck lazy `mir_built`) and Tier 1 (checked MIR) execution, a lightweight cached-args runner for zero-Cargo local runs before `vango` integration, compact agent-first CLI output (plus `--json`), and differential tests proving exact parity with native `cargo test` on `codec-fixture` plus deterministic zero-UB traps on borrowck-violating fixtures.

## Plan

- Create `driver/vm/` (member of the nightly workspace, sharing `rust2-driver` and `driver/rpath.rs`, zero config files) exposing both a reusable library API (for [vango integration](/quest/m2/mir-vm/vango-integration.md)) and the `rust2-vm` CLI binary:
  - **CLI surface:** `rust2-vm test [--yolo] [--filter <substr>] [--json] [--manifest-path <Cargo.toml>] [-p <pkg>] [--save-args <path> | --args-file <path>]` and `rust2-vm check [--yolo] [--json]`, printing compact agent-first verdicts (`pass`/`fail`, trap kind, source span) by default and structured JSON with `--json`.
  - **Compiler tiers (`rustc_driver`):**
    - Tier 0 (`--yolo`): override `providers.queries.mir_borrowck` to skip NLL borrow checking for non-opaque items, falling back to `rustc_borrowck::provide` only when an item's signature defines an opaque return type (`-> impl Trait` / `async fn` / closure, required by `type_of_opaque`); stop in `after_expansion` and discover `#[test]` items from `#[rustc_test_marker]` HIR, loading `tcx.mir_built(local_def_id)` lazily only for reached functions.
    - Tier 1 (checked MIR): run `after_analysis` (full `typeck`, `mir_borrowck`, drop elaboration, `optimized_mir`) while preserving rustc's incremental dependency graph on warm runs, execute reached `#[test]` functions from `optimized_mir`, and stop before LLVM codegen and linking.
  - **Safe generational slot-arena VM (zero `unsafe`):**
    - Flat `Vec<Slot>` with monotonic `epoch: u32` per slot bumped on `StorageDead` and frame exit -> O(1) deterministic `Trap::DanglingRef` with source span.
    - Per-slot lifecycle state (`Uninit | Live | Moved | Dead`) -> O(1) `Trap::UseAfterMove` and exact dynamic `Drop` semantics on `mir_built` without drop elaboration.
    - Native-speed `core`/`alloc`/`std` interception for `Vec<T>`, `Vec<u8>`, `String`, `Box<T>`, slices, arrays/iterators, `core::mem`, `core::num`, `core::cmp`, `core::fmt`, single-threaded atomics, and `core::panicking`, with container `version: u32` carried into `SliceRef` so container mutation traps as `Trap::StaleSlice`.
    - Explicit refusal with source span (`Trap::Unsupported`) for `extern "C"` FFI calls, inline `asm!`, and unsupported raw pointer operations or intrinsics.
- **Verification:**
  - Differential test suite running `codec-fixture`'s sync codec tests (varint QUIC + LeadingOnes, zigzag, `Decoder`, `Encoder`, `Prefix` fill/discard, `lite::Group`, `lite::Probe`, `Versions`, error paths, and panic paths) under both native `cargo test` and `rust2-vm test` (Tier 0 and Tier 1), asserting identical pass/fail outcomes and panic behavior.
  - Safety trap tests on a fixture with deliberate borrow-checker violations (`use-after-move`, returning ref to local, holding `&[u8]` across `Vec::push`, and harmless aliasing), proving Tier 1 rejects at compile time while Tier 0 compiles cleanly and traps deterministically with zero native UB.

## Related

- [mir-vm epic](/quest/m2/mir-vm/README.md) - records the settled architecture, proof tiers, and CLI contract
