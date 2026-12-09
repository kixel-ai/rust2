# [L] Elide proc-macro crate builds via portable expansion cache and WASM macros

## Goal

On cold checkouts and heterogeneous CI/agent hosts (Linux x86_64/aarch64, macOS), `vango` skips compiling proc-macro crates and their `syn`/`quote`/`proc-macro2` subtrees whenever a portable content-addressed token-stream expansion cache hits—or executes prebuilt `wasm32-wasip2` proc-macro components from the remote cache once upstream `-Z wasm-proc-macros` supports our macro graph.

## Plan

Grounded in the 2026-12-09 spike measurements:

- Compiling proc-macro crates + infra takes **15.6%** of a clean `moq-relay` build (`29.95 CPU-s`, including both `syn v2` + `syn v3` and `thiserror-impl v1` + `v2`), whereas proc-macro *expansion* is only **0.3%** (`0.65s`).
- `mbx 2.0.0` already caches native proc-macro `.so`s locally (418/418 hits on-host), so the remaining gap is **cross-host/cross-OS portability** and **skipping third-party proc-macro compilation** (`syn`, `serde_derive`, `thiserror-impl`, `tokio-macros`, `tracing-attributes` pulled in by `axum`/`tokio`/`reqwest`/`jsonwebtoken`).
- Token-stream expansion cache prototype (`pm_cache.py`, 25 structs + 5 enums) cut cold build instructions **-53.6%** (`37.87G -> 17.58G`) by removing `syn`/`quote`/`proc-macro2`/`serde_derive`/`thiserror-impl` from the build DAG, while saving **3.4%** on warm edits (`4.16G -> 4.02G`; warm generated-code CPU is addressed by [zero-syn reflection](/quest/m2/rust-lite/reflection-json.md)).
- **Cache key & spans**: key each invocation by `(rustc_version, invoked_macro_name, macro_crate_resolved_dep_closure_hash, target_cfg_and_pointer_width, input_tokens)`—including the exact exported macro name (so `serde::Serialize` and `serde::Deserialize` on the same item never collide) and the full transitive lockfile/feature closure of the macro crate (`syn`, `quote`, `proc-macro2`, etc.). Preserve or remap input spans on replay, allow-list only deterministic pure-derive macros (refusing env/FS-reading macros), and verify diagnostics match a non-cached build.
- Track `-Z wasm-proc-macros` (`wasm32-wasip2`): compiling `syn+quote+proc-macro2` to `wasm32-wasip1` costs identical instructions to native (`16.15G` vs `16.22G`) and yields a portable `1.6 MiB` `.wasm` (vs `2.8 MiB` native ELF), but `wasmtime` currently rejects `usage-derive` (`"too many locals"`).

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m2/vango/graph-and-cache.md) - provides the DAG scheduler that can elide proc-macro nodes on cache hit

## Related

- [Zero-syn static FieldDesc reflection JSON codec](/quest/m2/rust-lite/reflection-json.md) - eliminates warm generated-code CPU that expansion caching does not remove
