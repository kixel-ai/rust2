# [L] Lower MIR to flat bytecode, pass kla and moq-net pure tests, and benchmark CPU

## Goal

Lower reached MIR bodies into a compact, serializable flat bytecode representation (`.r2ir`) to cut VM execution CPU by 5 to 10x and skip `rustc` startup on cached reruns, expand native std/ecosystem shims so `kla`'s 27 serial unit tests and `moq-net`'s pure sync codec and route algebra tests pass differentially against native `cargo test`, and add `mir-vm` variants (`--yolo` and checked MIR) to [the build-speed benchmark](/bench/build/README.md) comparing exact same-test edit-to-verdict CPU and retired instructions against `cargo test` and Miri.

## Plan

- **Flat bytecode VM and `.r2ir` cache artifact (`driver/vm`, settled 2026-12-09 in `/quest-plan`):**
  - The spike's direct `rustc_middle::mir::Body` tree walker ran at ~6M steps/s (`0.53G` instructions for `codec-fixture`'s 1,000-varint loop = 613k steps).
  - Lower each reached monomorphized `mir::Body` once into a dense flat `Vec<Op>` with integer slot indices, direct jump offsets, pre-resolved builtin/callee IDs, and unboxed scalar fast paths, eliminating `rustc_middle` enum matching, string formatting, and `Val` cloning in the hot loop while keeping generational `epoch`, per-field move/drop state, container `version` safety checks, and pre-execution static refusal intact.
  - Serialize the lowered flat bytecode (omitting any separate public API hash in Stage 1 until a consumer uses it) into a compact binary `.r2ir` cache artifact keyed by `(driver_vm_digest, rustc_version, dep_info_input_hashes, build_script_output_hashes, dep_content_hashes, cfg_and_flags, selected_tests, proof_tier)`. Compute `driver_vm_digest` from the `driver/vm` producer executable digest (following `ffi/src/reuse.rs`) so lowering, format, or builtin-ID changes invalidate old entries; derive `dep_info_input_hashes` from `rustc` dep-info (covering `.rs` sources, `include_str!`/`include_bytes!`, and tracked `env!`) alongside `build_script_output_hashes`; define `dep_content_hashes` as full content/SVH digests of every transitively reachable dependency crate so hub body edits invalidate downstream `.r2ir` entries; include `selected_tests` so filtered runs never reuse bytecode missing another test's bodies or static refusal checks; and separate `proof_tier` (`yolo` vs `checked`, written only after full `tcx.analysis(())` succeeds with zero errors). Repeated runs matching the exact key load `.r2ir` directly without launching `rustc` (`0.006s` / `0.035G` measured on `poll_bench`; `21.1 ms` to serialize all 6,863 `moq-net` bodies). Verify cached `.r2ir` execution matches in-process VM execution and native `cargo test` identically and invalidates on source, dependency body, `include_str!`/`env!`, build-script, flag, test-selection, `proof_tier`, and `driver/vm` rebuild changes.
- **Coverage for `kla` serial unit tests and `moq-net` pure logic:**
  - Add safe native host shims for std and common pure ecosystem types required by `kla` and `moq-net`: `hashbrown::HashMap`/`HashSet`/`HashTable`, `std::collections::{HashMap, BTreeMap, VecDeque, BinaryHeap}`, `Rc`/`Arc`/`Cell`/`RefCell`, single-threaded `std::sync::Mutex` (`lock`, `get_mut`, poison, intercepting before `libc::syscall` futex calls), `siphasher` / `Hasher`, `bytes::{Bytes, BytesMut}`, `Display`/`Debug` formatting, and `#[should_panic(expected = ...)]` message matching.
  - **Named serial `kla` parity target:** `kla` has 32 unit tests in `kla/src/` (plus 2 integration tests in `kla/tests/trace.rs`); five unit tests (`threads_report_what_one_thread_does`, `threads_agree_on_a_larger_machine`, `threads_report_a_thread_s_own_panic`, `threads_report_a_verdict_one_thread_reaches_before_a_panic`, and `canonical_threads_report_what_one_thread_does` in `kla/src/lib.rs`) configure multi-threaded `Safety` checkers that reach `thread::scope` / `scope.spawn`. Prove differential equivalence against native `cargo test` across all **27 serial unit tests** in `kla` (and verify the 5 threaded tests are refused before execution with a source span, remaining covered by native `cargo test`), plus `moq-net`'s pure sync codec and route algebra tests at `bench/build/corpus.toml`'s pinned `moq` revision, under both Tier 0 (`--yolo`) and Tier 1 (checked MIR).
- **Same-test edit-to-verdict benchmark in `bench/build`:**
  - Add `mir-vm-yolo` and `mir-vm-checked` variants/scenarios to [the build-speed benchmark](/bench/build/README.md) (reusing `bench/build/corpus.toml`'s `moq` pin rather than maintaining a second harness and pin).
  - Measure interleaved warm edit-to-test-verdict `user + sys` CPU-seconds and retired `instructions:u` by applying the exact same edit and timing the **exact same package and test selection through execution to verdict** on `cargo test` (incremental and non-incremental), `cargo miri test`, and `rust2-vm test` (`--yolo` and checked via cached args) on:
    1. `codec-fixture` (single test and full 8-test suite)
    2. `kla` (single test and 27 serial unit tests)
    3. `moq-net` hub edit (same selected pure unit tests run through verdict on both `cargo test` and `rust2-vm`; keep full workspace `cargo nextest` rebuild as a separate reference row, never as a direct ratio)
  - Record exact speedup ratios and the remaining cold frontend instruction floor in [the build-speed benchmark report](/bench/build/README.md) to gate Stage 2.

## Hosts

- linux - [the build-speed benchmark](/bench/build/README.md) runs in a Linux Nix dev shell that reads perf counters

## Required

- [Build driver/vm crate and safe generational-arena MIR VM](/quest/m2/mir-vm/vm-core.md) - provides the MIR VM core, MIR sysroot plumbing, and `codec-fixture` baseline

## Related

- [Wire mir-vm into vango as vango test --yolo and --mir](/quest/m2/mir-vm/vango-integration.md) - plugs this bytecode VM into `vango`'s DAG scheduler once `vango` lands
- [moq-dev/moq#11228](https://github.com/moq-dev/moq/issues/11228) - downstream `moq-net` dogfooding once Stage 1 passes here
- [kixel-ai/quest#1717](https://github.com/kixel-ai/quest/issues/1717) - optional Tier 0 `vango test --yolo` agent integration once Stage 1 ships
