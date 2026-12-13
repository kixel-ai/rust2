# rust-wire: zero-config Rust wire and API contracts

## Goal

Build `rust-wire` (`rust2-wire`, with its own stable wire IR and compatibility checker) to extract wire schemas and HTTP API contracts directly from stock Rust `serde` types and `axum` routers with zero proc-macro annotations (`utoipa`, `utoipa-axum`, `schemars`), emitting OpenAPI 3.1 JSON, a backward-compatibility `wire.json` lockfile, and (in `m2`) direct TypeScript types and typed `fetch` clients for `moq.pro` and `moq`.

Non-goals: supporting custom handwritten `Serialize`/`Deserialize` impls by guesswork (refuse with a source span unless explicitly typed/described), replacing `rust2-ffi` for native in-process FFI bindings, or adding a config file for route/type mappings.

## Plan

- Replace macro-heavy schema derivation (`utoipa`, `utoipa-axum`, `schemars` in `moq.pro/rs/api/Cargo.toml`) with compiler-driven extraction over `rust2-driver` / `rust2-driver-launch`, cutting macro compile CPU and eliminating schema drift between Rust handlers and published contracts.
- Land [serde-and-lock](/quest/m1/rust-wire/serde-and-lock.md) first to give `moq` and `moq.pro` immediate zero-config `serde` extraction and directional `wire.json` backward-compatibility locking, then follow with [axum-openapi](/quest/m1/rust-wire/axum-openapi.md) (after `moq.pro` decouples runtime RBAC/audit policy from `utoipa` extensions in [moq-dev/moq.pro#6406](https://github.com/moq-dev/moq.pro/issues/6406)) and direct TypeScript client generation in [rust-wire-ts-client](/quest/m2/rust-wire-ts-client.md).

## Related

- [Generate TypeScript types and typed fetch client from rust-wire](/quest/m2/rust-wire-ts-client.md) - post-v1 TS client backend over the same wire IR
- [Unify rustc_private driver plumbing and shared MIR reachability walker](/quest/m1/driver-unify.md) - shared driver launch and sysroot plumbing
