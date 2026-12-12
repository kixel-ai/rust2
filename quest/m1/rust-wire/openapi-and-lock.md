# [L] Extract serde + axum routes to OpenAPI 3.1 and wire.json lock

## Goal

Build `rust2-wire` over `rust2-extract` to inspect stock Rust `serde` types and `axum::Router` route trees with zero annotations (`utoipa`, `utoipa-axum`, `schemars`), emit OpenAPI 3.1 JSON matching `moq.pro/rs/api`'s `openapi.public.json`, and maintain a `wire.json` backward-compatibility lockfile (`rust2-wire check`) covering both `moq.pro` HTTP APIs and `moq` JSON wire structs (`hang` catalog, `moq-json`, `moq-auth`).

Non-goals: TypeScript client generation (deferred to [rust-wire-ts-client](/quest/m2/rust-wire-ts-client.md)), guessing schemas for opaque manual `Serialize`/`Deserialize` impls or dynamically constructed runtime route strings (refuse with a source span), or introducing external schema config files.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`):
- ✅ Extract `serde` types and `axum` routes via `rust2-extract` to emit OpenAPI 3.1 JSON + `wire.json` backward-compatibility lock first (drop-in replacement for `utoipa`/`utoipa-axum`/`schemars` in `moq.pro/rs/api`, plus JSON schema lock for `moq` wire structs), leaving direct TS types/client to `m2` (rejected: `serde`-only without `axum`/OpenAPI; TS-only skipping OpenAPI).

Implementation:
- **Wire IR (`wire-ir` or module in `rust2-ir`):**
  - Represent JSON/wire data shapes (primitives, integer widths/signedness, strings, byte encodings, nullable/optional vs omitted fields, structs, externally/internally/adjacently/untagged enums, maps, tuples, newtypes, doc comments) and HTTP endpoints (method, path template, path/query/header/JSON request parameters, status-coded response schemas, auth/error variants).
- **`serde` + `axum` extraction via `rust2-extract`:**
  - Read `#[derive(Serialize, Deserialize)]` and all standard `#[serde(...)]` attributes (`rename`, `rename_all`, `alias`, `tag`, `content`, `untagged`, `flatten`, `default`, `skip`, `skip_serializing_if`, `transparent`, `with` for known std/ecosystem types such as `uuid`, `chrono`/`time`/`jiff`, `url`, `bytes`, `http::StatusCode`). Refuse unsupported `serde` attributes or opaque manual `Serialize`/`Deserialize` impls with exact source spans.
  - Walk `axum::Router` builder graphs (`.route(...)`, `.nest(...)`, `.merge(...)`, `get`/`post`/`put`/`patch`/`delete` method routers) from a named router constructor function, resolving handler signatures (`Path<T>`, `Query<T>`, `Json<T>`, `State<_>` ignored, `Extension<_>` ignored, `impl IntoResponse` / `Result<Json<T>, AppError>` / `(StatusCode, Json<T>)`).
  - Derive OpenAPI operation metadata and error responses with zero `#[utoipa::path]` annotations: derive `operationId` from the handler function path/name, `summary`/`description` from Rust doc comments, `tags` from `.nest(...)` prefix or module path, and 4xx/5xx error response status codes + payload schemas by statically analyzing `AppError`'s `IntoResponse` match arms (requiring every `StatusCode` / body variant in `IntoResponse` to be statically resolvable). Refuse non-literal dynamic path strings or opaque, non-analyzable custom `FromRequest`/`IntoResponse` bodies with exact source spans.
- **OpenAPI 3.1 emitter & `wire.json` backward-compatibility lock:**
  - Emit deterministic, sorted OpenAPI 3.1 JSON (zero nondeterministic map ordering).
  - Emit canonical `wire.json` and implement `rust2-wire check` (reusing `ffi/src/lock.rs`'s structural compatibility diff model): classify changes as compatible (adding optional request fields, adding response fields/endpoints, widening accepted inputs) vs breaking (removing/renaming fields or enum variants, tightening types, changing tag representation, removing routes, adding required request fields) with source spans.
- **Verification and dogfooding:**
  - Differential test suite: serialize/deserialize Rust fixture values with `serde_json` and validate every payload against the emitted OpenAPI 3.1 / JSON Schema (catching any mismatch in `serde` tag/rename/flatten/optional semantics), plus negative compile-fail tests verifying unsupported constructs error with source spans.
  - Dogfood against `moq.pro/rs/api`: diff the generated OpenAPI 3.1 output against `moq.pro/rs/api`'s existing `utoipa`-generated `openapi.public.json` (confirming parity and measuring compile-CPU savings from dropping `utoipa` + `utoipa-axum` + `schemars`), and lock `moq`'s `hang` catalog / `moq-json` / `moq-auth` wire structs.
