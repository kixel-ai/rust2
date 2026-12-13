# [S] Speed up the web export's MIR walk in rust2-ffi

## Goal

Profile the web export's whole-program MIR walk (`nightly/extract/src/wasm.rs`) and cut its cost for every web export, edited or not, without dropping any compile-time refusal and with byte-for-byte identical IR, refusals, and bindings against the current walk. Measure before and after with `just ffi self-profile`.

Non-goals: caching the walk's results, duplicating `ffi/src/cli.rs`'s gating of the walk to web exports, adding a config file, or changing `rust2-ir`'s schema.

## Plan

Measured (`just ffi self-profile`, [bench/ffi/README.md](/bench/ffi/README.md)'s "The export's own passes"): the leaf proofs (`leaf.rs`) take under 0.1 s of a 184 CPU-second stand-in export, so they get no cache; the web walk takes 18 s, 14% of the web export's CPU and a quarter of its wall time, run alone after every crate is checked.

Find where the 18 s goes (MIR decoding, monomorphic resolution, or the reachability graph) with finer `-Zself-profile` activities or `perf`, then cut the dominant cost and record the new number in the bench README.

Decided 2026-12-13 by the maintainer ([#1735](https://github.com/kixel-ai/rust2/pull/1735#issuecomment-7672940332)): ✅ speed up the walk itself (rejected: a whole-input cache, since the driver writes the glue afresh each export so any edit misses it, which is exactly the case that matters; a per-body cache, since incremental reachability is far more code to prove equal to an uncached walk; dropping the work, since at 18 s, about a quarter of a web export's wall time, the walk is too expensive to leave).
