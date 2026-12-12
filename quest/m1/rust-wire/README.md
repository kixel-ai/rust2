# rust-wire: zero-config Rust wire and API contracts

## Goal

Build `rust-wire` (`rust2-wire`, over `rust2-extract` and `ffi/src/lock.rs`'s diff architecture) to extract wire schemas and HTTP API contracts directly from stock Rust `serde` types and `axum` routers with zero proc-macro annotations (`utoipa`, `utoipa-axum`, `schemars`), emitting OpenAPI 3.1 JSON, a backward-compatibility `wire.json` lockfile, and (in `m2`) direct TypeScript types and typed `fetch` clients for `moq.pro` and `moq`.

Non-goals: supporting custom handwritten `Serialize`/`Deserialize` impls by guesswork (refuse with a source span unless explicitly typed/described), replacing `rust2-ffi` for native in-process FFI bindings, or adding a config file for route/type mappings.

## Plan

- Replace macro-heavy schema derivation (`utoipa`, `utoipa-axum`, `schemars` in `moq.pro/rs/api/Cargo.toml`) with compiler-driven extraction over `rust2-extract`, cutting macro compile CPU and eliminating schema drift between Rust handlers and published contracts.
- Land [openapi-and-lock](/quest/m1/rust-wire/openapi-and-lock.md) in `m1` first to give `moq.pro/rs/api` an immediate drop-in OpenAPI 3.1 generator and `moq`/`moq.pro` a wire backward-compatibility lock (`wire.json`), then follow up with direct TypeScript client generation in [rust-wire-ts-client](/quest/m2/rust-wire-ts-client.md).

## Related

- [Generate TypeScript types and typed fetch client from rust-wire](/quest/m2/rust-wire-ts-client.md) - post-v1 TS client backend over the same wire IR
- [Unify rustc_private driver plumbing and shared MIR reachability walker](/quest/m2/driver-unify.md) - shared driver launch and sysroot plumbing
