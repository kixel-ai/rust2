# [S] Cut rust2-vm::cache::replay below 30s on macOS

## Goal

Profile `rust2-vm::cache::replay` on macOS and cut its runtime safely below nextest's 30-second slow threshold without raising timeouts or weakening full-analysis and cache-identity checks.

Non-goals: raising nextest slow/terminate timeouts, loosening [PR #1934](https://github.com/kixel-ai/rust2/pull/1934)'s checked-analysis requirement before execution or replay, or weakening producer or dependency cache-identity checks.

## Plan

On macOS aarch64 (`mini`), `rust2-vm::cache::replay` (`nightly/driver/vm/tests/cache.rs`) exceeded nextest's 30s slow mark (~33s alone) and hit the 60s terminate timeout during `just ci` on [PR #2005](https://github.com/kixel-ai/rust2/pull/2005). The test currently spawns 24 sequential subprocesses (19 `rust2-vm` runs and 5 `rustc` leaf/dep builds), and `Cache::new` (`nightly/driver/vm/src/cache.rs:198-215`) BLAKE3-hashes the entire `env::current_exe()` binary on every run.

- **Profile first:** instrument and time `replay` itself (excluding Cargo's test-binary build) on macOS (`mini`), both alone and under the full `driver` lane, separating:
  1. Subprocess launch overhead.
  2. Producer fingerprint I/O (`Cache::new`'s full-binary BLAKE3 self-hash).
  3. Rustc analysis/lowering on misses vs cache-hit validation.
  4. Guest bytecode execution.
  5. Helper `rustc` builds of `leaf.rs`/`dep.rs`.
- **Fix measured bottlenecks:**
  - Fix measured production overhead (such as producer-fingerprint cost if `current_exe()` hashing dominates) without weakening producer identity guarantees or the rebuilt-producer invalidation check.
  - If repeated subprocess launches dominate, deduplicate overlapping selector launches (`selected`, `ru`, `ru --skip other`, `ru --skip absent`) or move selector-only matching assertions into fast unit tests while preserving: one real miss-to-hit guest replay with guest output, distinct invalidation cases (ambiguous module `E0761`, `--cfg`, env var, `include_str!`, `include_bytes!`, `rerun-if-changed`, source edits), transitive-stale `E0460` rejection, and full-analysis guarantees.
- **Verify:** report paired before/after timings on the same macOS host (`mini`) for both focused `replay` and the full `driver` suite (`nix develop --command quest gate just driver test`), confirming `replay` completes safely under 30s with existing nextest thresholds intact.

## Hosts

- macos - reproduce, profile, and verify the macOS slowdown on `mini`

## Closes

- [#2017](https://github.com/kixel-ai/rust2/issues/2017)
