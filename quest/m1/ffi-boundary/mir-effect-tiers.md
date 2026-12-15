# [M] Generalize MIR leaf proofs into tiered effect facts for Node, Python, and Kotlin

## Goal

Generalize `nightly/extract/src/leaf.rs` into tiered MIR effect facts (`no_foreign_callback`, `no_block`, `trivial_drop`) carried in `rust2-ir` under the existing `PROVEN` gate, and use them to skip Node-API's 20 µs spin-relay worker on `no_foreign_callback` sync calls, skip Python's `WAITS` event-loop lookup on `no_foreign_callback` calls and GIL release on `trivial_drop` `handle_dealloc`, and expand Kotlin's `@FastNative` to all `no_block` methods (including flat-record reads and `Result`), with before/after benchmarks in `bench/ffi/README.md`.

Non-goals: weakening `PROVEN` soundness guards, making blocking or callback-invoking calls skip their guards, or changing public binding APIs.

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` in `rust2`):
- ✅ **Generalize `nightly/extract/src/leaf.rs` into tiered MIR effect facts** (`no_foreign_callback`, `no_block`, `trivial_drop`) rather than keeping `leaf.rs`'s ~3% scalar-only leaf set with ad-hoc runtime-only heuristics (rejected: keeping `leaf.rs` unchanged and using only local runtime heuristics).

Implementation:
- **MIR effect tiers (`nightly/extract/src/leaf.rs`, `ffi/ir/src/ir.rs`):**
  - Reuse the existing MIR call-graph walker (and shared analysis from `rust-pure` where applicable) to prove three orthogonal facts per exported callable / object destructor under `PROVEN`:
    1. `no_foreign_callback`: reachable MIR invokes no foreign callback, closure, foreign reader, or foreign future poll (and no indirect/dyn call that could reach one).
    2. `no_block`: reachable MIR takes no locks, performs no I/O or waits, has no unbounded loops, and calls no foreign code (generalizing `Abi::leaf` beyond scalar-only returns/non-`Result` signatures).
    3. `trivial_drop`: an exported object's `Drop` glue satisfies `no_block` and `no_foreign_callback` (e.g., plain memory deallocation / scalar drops).
  - Serialize these facts in `rust2-ir` (`api.json` stays backward-compatible with additive fields or defaults).
- **Per-binding wiring:**
  - **Node-API (`ffi/node/`, `ffi/std/node.rs`):** skip `serve_relays` worker-thread offloading and the 20 µs spin loop on `no_foreign_callback` sync calls even when `tokens.size > 0` (eliminating the measured 40 ns -> 215 ns wall / 429 ns CPU penalty in `bench/ffi/README.md:1541-1547`).
  - **Python (`ffi/py/`):** skip `waited_loop()` / `asyncio._get_running_loop()` in `rt::call` on `no_foreign_callback` sync calls even when `WAITS != 0`, and skip `PyEval_SaveThread`/`PyEval_RestoreThread` in `handle_dealloc` (`ffi/py/runtime/python.rs:2286`) for `trivial_drop` objects.
  - **Kotlin (`ffi/kt/`):** apply `@FastNative` (and R8 keep + `RegisterNatives` entries) to all `no_block` JNI entry points — including flat-record getters/methods and `Result`-returning non-blocking methods — rather than only the ~3% scalar-only subset (`bench/ffi/README.md:401-403`), keeping the `PROVEN` runtime fallback for unproven profiles.
- **Verification:**
  - Add negative tests proving a function that reaches a foreign callback, lock, or non-trivial `Drop` does *not* receive the corresponding tier, and positive differential tests exercising Node calls while a callback token is live, Python calls while a future is pending, and Kotlin `@FastNative` on ART.
  - Record before/after `just ffi bench` and `just ffi bench-android` measurements in `bench/ffi/README.md`.

## Required

- [Move rust2-ffi umbrella CLI and integration tests to stable](/quest/m1/ffi-split/stable-umbrella.md) - lands the final `rust2-ir` / `rust2-extract` boundary before adding tiered MIR effect facts

## Related

- [Rewrite rust2-node as a direct native Node-API binding](/quest/m1/node-native-api.md) - consumes `no_foreign_callback` in native Node-API dispatch
- [Bypass the C ABI in rust2-py](/quest/m1/ffi-boundary/python-direct-glue.md) - consumes `no_foreign_callback` and `trivial_drop` in direct CPython glue
- [Bypass the C ABI and byte codec in rust2-kt](/quest/m1/ffi-boundary/kotlin-direct-glue.md) - consumes `no_block` for expanded `@FastNative` coverage
