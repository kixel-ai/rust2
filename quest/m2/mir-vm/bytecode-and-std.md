# [L] Lower MIR to flat bytecode, pass kla and moq-net pure tests, and benchmark CPU

## Goal

Lower reached MIR bodies into a compact flat bytecode representation to cut VM execution CPU by 5 to 10x, expand native std/ecosystem shims so `kla`'s full 33-test suite and `moq-net`'s pure sync codec and route algebra tests pass differentially against native `cargo test`, and add a reproducible `perf stat` CPU and retired-instruction benchmark suite (`bench/mir-vm/`) comparing `rust2-vm`, `cargo test`, and Miri.

## Plan

- **Flat bytecode VM (`driver/vm`):**
  - The spike's direct `rustc_middle::mir::Body` tree walker ran at ~6M steps/s (`0.53G` instructions for `codec-fixture`'s 1,000-varint loop = 613k steps).
  - Lower each reached monomorphized `mir::Body` once into a dense flat `Vec<Op>` with integer slot indices, direct jump offsets, pre-resolved builtin/callee IDs, and unboxed scalar fast paths, eliminating `rustc_middle` enum matching, string formatting, and `Val` cloning in the hot loop while keeping the generational `epoch` and container `version` safety checks intact.
- **Coverage for `kla` and `moq-net` pure logic:**
  - Add safe native host shims for std and common pure ecosystem types required by `kla` and `moq-net`: `hashbrown::HashMap`/`HashSet`/`HashTable`, `std::collections::{HashMap, BTreeMap, VecDeque, BinaryHeap}`, `siphasher` / `Hasher`, `bytes::{Bytes, BytesMut}`, `Display`/`Debug` formatting, and `#[should_panic(expected = ...)]` message matching.
  - Prove differential equivalence against native `cargo test` across all 33 unit tests in `kla` and `moq-net`'s pure sync codec and route algebra tests (pinned `moq` revision) under both Tier 0 (`--yolo`) and Tier 1 (checked MIR).
  - Any test reaching unsupported FFI or `unsafe` continues to fail loud with its exact source span.
- **Reproducible CPU and instruction benchmark (`bench/mir-vm/`):**
  - Measure interleaved warm edit-to-test-verdict `user + sys` CPU-seconds and retired `instructions:u` across `cargo test` (incremental and non-incremental), `cargo miri test`, and `rust2-vm test` (`--yolo` and checked via cached args) on:
    1. `codec-fixture` (single test and full 8-test suite)
    2. `kla` (single test and full 33-test suite)
    3. Pinned `moq-net` hub edit (pure unit tests vs workspace `cargo nextest` rebuild)
  - Record exact speedup ratios and the remaining cold frontend instruction floor in `bench/mir-vm/README.md` to gate Stage 2.

## Required

- [Build driver/vm crate and safe generational-arena MIR VM](/quest/m2/mir-vm/vm-core.md) - provides the MIR VM core and `codec-fixture` baseline

## Related

- [Wire mir-vm into vango as vango test --yolo and --mir](/quest/m2/mir-vm/vango-integration.md) - plugs this bytecode VM into `vango`'s DAG scheduler once `vango` lands
- [moq-dev/moq#11228](https://github.com/moq-dev/moq/issues/11228) - downstream `moq-net` dogfooding once Stage 1 passes here
- [kixel-ai/quest#1717](https://github.com/kixel-ai/quest/issues/1717) - optional Tier 0 `vango test --yolo` agent integration once Stage 1 ships
