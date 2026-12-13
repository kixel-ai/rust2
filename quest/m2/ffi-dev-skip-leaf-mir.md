# [S] Cache or cut the web export's MIR walk in rust2-ffi

## Goal

Decide whether the web export's whole-program MIR walk (`nightly/extract/src/wasm.rs`) gets a content-hash cache, and build it if so, without dropping any compile-time refusal and with byte-for-byte identical IR, refusals, and bindings against an uncached run.

Non-goals: duplicating `ffi/src/cli.rs`'s gating of the walk to web exports, adding a config file, or changing `rust2-ir`'s schema.

## Plan

Measured (`just ffi self-profile`, [bench/ffi/README.md](/bench/ffi/README.md)'s "The export's own passes"): the leaf proofs (`leaf.rs`) take under 0.1 s of a 184 CPU-second stand-in export, so they get no cache; the web walk takes 18 s, 14% of the web export's CPU and a quarter of its wall time, run alone after every crate is checked.

The export wraps the glue crate in its own driver, outside mbx, and writes the glue afresh each export, so every web export walks again. A key of the walk's whole input (every reached crate's hash, the glue, target, and flags) hits only on an export whose sources did not change; an edit to any own crate misses it. A per-body cache that survives such edits re-derives reachability incrementally, much of rustc's own incremental work.

## Waiting

- Maintainer: The web export's MIR walk takes 18 s of the stand-in's web export (14% of its CPU, a quarter of its wall time), while the leaf proofs take under 0.1 s and get no cache. What should this quest build for the walk?
  - Profile and speed up the walk itself (Recommended) - finds where the 18 s goes (MIR decoding, monomorphic resolution, or the graph) and cuts it for every export, edited or not, with no cache to keep correct
  - Whole-input cache - skips the walk only on an export whose sources are unchanged, which an edit-to-export loop never has
  - Per-body cache - reuses unchanged bodies' reachability across edits, but re-derives reachability incrementally, much more code to prove equal to an uncached walk
  - Drop it - the walk runs only for web exports, and 18 s is acceptable for now
