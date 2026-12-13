# [M] Expose per-build cache outcomes and reset-aware host counters in vango

## Goal

Expose an opt-in, machine-readable per-build cache outcome summary for both `vango` and `vango-shim` (correlatable to one build attempt without reading logs, scanning the store, or touching `admin.sock`, keeping paths, arguments, and other builds' data private), and make `vangod`'s cumulative host counters readable independently of SQLite store inventory with a reset identifier.

Non-goals: interactive local miss-diff and critical-path explanations (owned by [explain](/quest/m1/vango/explain.md)), leaking workspace paths or command-line arguments into shared daemon metrics, or blocking a build when a telemetry collector is absent.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`):
- ✅ Ship `#1692`'s privacy-preserving per-build cache telemetry and reset-aware host counters in `m0/vango-cache/` first, then layer interactive local miss-diff and critical-path attribution on top in [explain](/quest/m1/vango/explain.md) (rejected: shipping only `#1692` without `vango explain`; dropping both).

Implementation:
- **Per-build outcome accounting (`vango` and `vango-shim`):**
  - Replace collapsed `Option` lookup returns (e.g., `vango/crates/vango/src/cache.rs:76-108`) with a typed outcome enum so every action records one final disposition once: `local_hit`, `remote_hit`, `compiled` (with coarse miss reason: `no_observation`, `input_mismatch`, `result_unavailable` when an observation matched but the action or an S3 blob was gone/expired, `busy`, `corrupt`, or `disabled`), `bypassed`, or `failed`, plus an `incomplete` flag when coverage was partial (daemon unreachable, untraced fallback, or skipped wrapper actions).
  - Never double-count a remote fetch that is immediately consumed locally or multi-namespace probes within one `vango-shim` lookup.
  - Emit a compact JSON build summary when opted in (e.g. via an env/CLI path written atomically at build end, or NDJSON per invocation for Cargo-driven `vango-shim` builds keyed by a caller-supplied attempt ID), containing counts and coarse categories only—never file paths, CLI arguments, env values, or other builds' data. Missing or unwritable collector destinations must never fail or block a build.
- **Reset-aware `vangod` host counters:**
  - Separate cheap in-memory cumulative counters from `Store::stats`'s SQLite inventory scan (`vango/crates/vango-cache/src/store.rs:591-602`) so live host scrapers read counters in O(1) without touching disk.
  - Attach a daemon boot/reset identifier (`reset_id` generated on daemon start) to counter responses, and document the exact semantics of overlapping lookup vs final action counters so consumers never sum them into false hit totals.
- **Verification:**
  - Exercise cold, local-warm, and remote-warm builds, overlapping concurrent builds on one daemon (proving build A's summary never includes build B's actions), and a daemon restart between counter samples (proving `reset_id` changes).
  - Measure counter-read and summary-write overhead as the store grows, confirming zero impact on build latency and clean behavior when no collector is configured.

## Closes

- [#1692](https://github.com/kixel-ai/rust2/issues/1692)

## Related

- [Explain vango cache misses and critical-path build costs](/quest/m1/vango/explain.md) - builds local diff and critical-path attribution on these typed outcomes
- [Benchmark vango-cache parity against mbx 2.0 and file fleet cutover issues](/quest/m0/vango-cache/parity-and-cutover.md) - uses per-build outcome accounting during fleet cutover
