# [M] Extract serde wire schemas and enforce wire.json compatibility lock

## Goal

Build `rust2-wire` over `rust2-driver` / `rust2-driver-launch` and `rust2-extract` to extract stock Rust `serde` types with zero schema-macro annotations (`schemars`, `utoipa`), emit a canonical `wire.json` schema lockfile, and enforce directional backward-compatibility checks (`rust2-wire check`) covering `moq` wire structs (`hang` catalog, `moq-json`, `moq-auth`) and `moq.pro` API/webhook payload types.

Non-goals: `axum::Router` route extraction and OpenAPI 3.1 emission (split to [axum-openapi](/quest/m1/rust-wire/axum-openapi.md) while `moq.pro` decouples runtime RBAC/audit from `utoipa`), TypeScript client generation (deferred to [rust-wire-ts-client](/quest/m2/rust-wire-ts-client.md)), guessing schemas for opaque manual `Serialize`/`Deserialize` impls (refuse with a source span), or external schema config files.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`):
- ✅ Split `rust-wire` in `m1` so zero-config `serde` extraction + directional `wire.json` compatibility locking lands first here, while `axum` -> OpenAPI 3.1 emission and `utoipa` replacement follow in [axum-openapi](/quest/m1/rust-wire/axum-openapi.md) after `moq.pro` decouples runtime RBAC/audit policy from `utoipa` OpenAPI extensions ([moq-dev/moq.pro#6406](https://github.com/moq-dev/moq.pro/issues/6406)) (rejected: coupling `rust-wire` to app-specific OpenAPI `x-*` RBAC policy extensions; keeping a single monolithic quest that breaks `moq.pro` auth).

Implementation:
- **Wire IR (`wire-ir` or module in `rust2-ir`):**
  - Represent JSON/wire data shapes cleanly: primitives, integer widths/signedness, strings, byte encodings, optional omitted fields vs explicit `null`, structs, externally/internally/adjacently/untagged enums, maps, tuples, newtypes, and doc comments, structured so [axum-openapi](/quest/m1/rust-wire/axum-openapi.md) and [rust-wire-ts-client](/quest/m2/rust-wire-ts-client.md) reuse it unchanged.
- **Zero-config `serde` extraction via `rust2-extract`:**
  - Read `#[derive(Serialize, Deserialize)]` and standard `#[serde(...)]` attributes (`rename`, `rename_all`, `alias`, `tag`, `content`, `untagged`, `flatten`, `default`, `skip`, `skip_serializing_if`, `transparent`, and `with` for known std/ecosystem types such as `uuid`, `chrono`/`time`/`jiff`, `url`, `bytes`, `http::StatusCode`).
  - Refuse unsupported `serde` attributes or opaque manual `Serialize`/`Deserialize` impls with exact source spans, never guessing or silently skipping.
- **Canonical `wire.json` lock and directional compatibility checker (`rust2-wire check`):**
  - Emit deterministic, sorted `wire.json` (zero nondeterministic map ordering).
  - Reuse `ffi/src/lock.rs`'s structural compatibility diff architecture with **directional** (request/input vs response/output vs bidirectional) variance rules: e.g., adding an enum variant or optional field is compatible or breaking depending on whether the type is serialized (producer -> consumer) or deserialized (consumer -> producer), and removing/renaming fields, tightening types, changing tag representation, or changing wire formats always fails with source spans.
- **Verification and dogfooding:**
  - Differential test suite: serialize/deserialize Rust fixture values with `serde_json` and validate every payload against the extracted wire schema (covering tag/rename/flatten/optional/null/newtype semantics), plus negative compile-fail tests proving unsupported constructs error with source spans and compatibility tests proving directional enum/field breaks fail `rust2-wire check`.
  - Dogfood on `moq`'s `hang` catalog, `moq-json`, and `moq-auth` wire structs plus `moq.pro`'s JSON/webhook payload structs.

## Related

- [Unify rustc_private driver plumbing and shared MIR reachability walker](/quest/m1/driver-unify.md) - shared driver launch/sysroot plumbing (`rust2-wire` does not need the MIR reachability walker and builds directly on `rust2-driver` / `rust2-driver-launch`)
- [Extract axum routes to OpenAPI 3.1 with differential parity](/quest/m1/rust-wire/axum-openapi.md) - builds HTTP route extraction and OpenAPI 3.1 emission on this wire IR
- [Generate TypeScript types and typed fetch client from rust-wire](/quest/m2/rust-wire-ts-client.md) - post-v1 TS backend over this wire IR
