# [L] Extract axum routes to OpenAPI 3.1 with differential parity

## Goal

Extend `rust2-wire` to extract `axum::Router` route trees with zero `utoipa`/`utoipa-axum` annotations, emit deterministic OpenAPI 3.1 JSON (preserving intentional operation names, webhook contracts, and error responses), and prove differential parity against `moq.pro/rs/api`'s `openapi.public.json` before replacing `utoipa`.

Non-goals: modeling `moq.pro`'s runtime RBAC (`x-permissions`, `x-role`, `x-session`, `x-media`, `x-public`) or audit-logging policy inside OpenAPI `x-*` extensions (decoupled into typed route data in `moq.pro` per [moq-dev/moq.pro#6406](https://github.com/moq-dev/moq.pro/issues/6406)), TypeScript client generation (deferred to [rust-wire-ts-client](/quest/m2/rust-wire-ts-client.md)), or guessing dynamically constructed route strings (refuse with a source span).

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`):
- ✅ Keep `rust2-wire` free of app-specific OpenAPI `x-*` RBAC/audit policy extensions; decouple `moq.pro/rs/api`'s runtime `rbac::Rules::from_openapi` and `outcome::Logged::new` into typed route policy first ([moq-dev/moq.pro#6406](https://github.com/moq-dev/moq.pro/issues/6406)) and require differential OpenAPI parity before replacing `utoipa` (rejected: extracting `moq.pro` `x-*` policy extensions in `rust-wire`; replacing `utoipa` before decoupling runtime auth/audit).

Implementation:
- **HTTP endpoint IR and `axum::Router` extraction:**
  - Extend `wire-ir` from [serde-and-lock](/quest/m1/rust-wire/serde-and-lock.md) with HTTP endpoints (method, path template, path/query/header/JSON request parameters, status-coded response schemas, error variants, and webhook contracts).
  - Walk `axum::Router` builder graphs (`.route(...)`, `.nest(...)`, `.merge(...)`, `get`/`post`/`put`/`patch`/`delete` method routers) from a named router constructor function, resolving handler signatures (`Path<T>`, `Query<T>`, `Json<T>` including thin wrapper extractors over `axum::Json`, `State<_>` ignored, `Extension<_>` ignored, `impl IntoResponse` / `Result<Json<T>, AppError>` / `(StatusCode, Json<T>)`).
  - Derive OpenAPI metadata cleanly with zero external config: derive `operationId` directly from the handler function name (using deterministic camelCase/module disambiguation so `moq.pro` renames any handler whose wire `operationId` differs, or uses an opt-in inline source marker next to the handler per `AGENTS.md`), `summary`/`description` from doc comments, `tags` from `.nest(...)` prefix or module path, and 4xx/5xx error response status codes + payload schemas by statically analyzing `AppError`'s `IntoResponse` match arms.
  - Refuse non-literal dynamic path strings or opaque, non-analyzable custom `FromRequest`/`IntoResponse` bodies with exact source spans.
- **OpenAPI 3.1 emitter and route compatibility checks:**
  - Emit deterministic, sorted OpenAPI 3.1 JSON covering both HTTP routes and declared webhook contracts.
  - Extend `wire.json` and `rust2-wire check` to cover route removals, method/path changes, added required request parameters, and response/error schema breaks with directional variance.
- **Verification and dogfooding:**
  - Differential test suite validating live fixture `axum` request/response JSON against emitted OpenAPI 3.1 schemas, plus compile-fail tests for dynamic routes and opaque extractors/responses.
  - Dogfood against `moq.pro/rs/api` once [moq-dev/moq.pro#6406](https://github.com/moq-dev/moq.pro/issues/6406) lands: diff the generated OpenAPI 3.1 output against `openapi.public.json` (confirming parity across routes, operation names, schemas, and webhooks) and measure compile-CPU savings from dropping `utoipa` + `utoipa-axum` + `schemars`.

## Waiting

- moq-dev/moq.pro: [moq-dev/moq.pro#6406](https://github.com/moq-dev/moq.pro/issues/6406) decouples `/v1` runtime RBAC (`rbac::Rules::from_openapi`) and audit logging (`outcome::Logged::new`) from `utoipa` OpenAPI extensions into typed route policy data so `rust2-wire` can replace `utoipa` cleanly; check issue status before cutting `moq.pro` over.

## Required

- [Extract serde wire schemas and enforce wire.json compatibility lock](/quest/m1/rust-wire/serde-and-lock.md) - provides `wire-ir`, `serde` extraction, and directional `wire.json` diffing

## Related

- [Generate TypeScript types and typed fetch client from rust-wire](/quest/m2/rust-wire-ts-client.md) - consumes this extracted `axum` + `serde` IR to generate TS clients
