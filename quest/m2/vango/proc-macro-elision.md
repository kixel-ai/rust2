# [L] Elide proc-macro crate builds via portable expansion cache and WASM macros

## Goal

On cold checkouts and heterogeneous CI/agent hosts (Linux x86_64/aarch64, macOS), `vango` skips compiling proc-macro crates and their `syn`/`quote`/`proc-macro2` subtrees whenever a portable content-addressed token-stream expansion cache hits—or executes prebuilt `wasm32-wasip2` proc-macro components from the remote cache once upstream `-Z wasm-proc-macros` supports our macro graph.

## Plan

Grounded in the 2026-12-09 spike measurements:

- Compiling proc-macro crates + infra takes **15.6%** of a clean `moq-relay` build (`29.95 CPU-s`, including both `syn v2` + `syn v3` and `thiserror-impl v1` + `v2`), whereas proc-macro *expansion* is only **0.3%** (`0.65s`).
- `mbx 2.0.0` already caches native proc-macro `.so`s locally (418/418 hits on-host), so the remaining gap is **cross-host/cross-OS portability** and **skipping third-party proc-macro compilation** (`syn`, `serde_derive`, `thiserror-impl`, `tokio-macros`, `tracing-attributes` pulled in by `axum`/`tokio`/`reqwest`/`jsonwebtoken`).
- Token-stream expansion cache prototype (`pm_cache.py`, 25 structs + 5 enums) cut cold build instructions **-53.6%** (`37.87G -> 17.58G`) by removing `syn`/`quote`/`proc-macro2`/`serde_derive`/`thiserror-impl` from the build DAG, while saving only **3.4%** on warm edits (because compiling the generated code dominates warm edits—addressed by [zero-syn reflection](/quest/m2/rust-lite/reflection-json.md)).
- Key portable expansions by `(rustc_version, macro_crate@version+features, pointer_width, canonical_input_tokens)` and only allow-list deterministic pure-derive macros (refusing macros that touch env/FS).
- Track `-Z wasm-proc-macros` (`wasm32-wasip2`): compiling `syn+quote+proc-macro2` to `wasm32-wasip1` costs identical instructions to native (`16.15G` vs `16.22G`) and yields a portable `1.6 MiB` `.wasm` (vs `2.8 MiB` native ELF), but `wasmtime` currently rejects `usage-derive` (`"too many locals"`).

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m2/vango/graph-and-cache.md) - provides the DAG scheduler that can elide proc-macro nodes on cache hit

## Related

- [Zero-syn static FieldDesc reflection JSON codec](/quest/m2/rust-lite/reflection-json.md) - eliminates warm generated-code CPU that expansion caching does not remove
