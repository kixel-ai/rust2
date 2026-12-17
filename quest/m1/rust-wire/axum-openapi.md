# [L] Extract axum routes to OpenAPI 3.1 with differential parity

## Goal

Extend `rust2-wire` to extract `axum::Router` route trees with zero `utoipa`/`utoipa-axum` annotations, emit deterministic OpenAPI 3.1 JSON (preserving intentional operation names, webhook contracts, and error responses), and prove differential parity against `moq.pro/rs/api`'s `openapi.public.json` before replacing `utoipa`.

Non-goals: modeling `moq.pro`'s runtime RBAC (`x-permissions`, `x-role`, `x-session`, `x-media`, `x-public`) or audit-logging policy inside OpenAPI `x-*` extensions (decoupled into typed route data in `moq.pro` per [moq-dev/moq.pro#6406](https://github.com/moq-dev/moq.pro/issues/6406)), TypeScript client generation (deferred to [rust-wire-ts-client](/quest/m2/rust-wire-ts-client.md)), or guessing dynamically constructed route strings (refuse with a source span).

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`):
- ✅ Keep `rust2-wire` free of app-specific OpenAPI `x-*` RBAC/audit policy extensions; decouple `moq.pro/rs/api`'s runtime `rbac::Rules::from_openapi` and `outcome::Logged::new` into typed route policy first ([moq-dev/moq.pro#6406](https://github.com/moq-dev/moq.pro/issues/6406)) and require differential OpenAPI parity before replacing `utoipa` (rejected: extracting `moq.pro` `x-*` policy extensions in `rust-wire`; replacing `utoipa` before decoupling runtime auth/audit).

Decided 2026-12-17 (afk, /quest-afk): Keep publication policy (unpublished-route/schema filtering, default ApiError, open response enums) in moq.pro and reuse its typed registry, webhook declarations and document transforms around rust2-wire's generated schemas. Modeling publication policy inside rust2-wire would couple the extractor to one application. The [typed registration change](https://github.com/moq-dev/moq.pro/pull/6604) cleared the runtime-policy wait. Select the expanded registration constructor, including both router fields and MethodFilter calls. Only selected operations root the directional graph. Webhook bodies are outputs and acknowledgements are inputs. Verify object-only JSON wrappers, merge patches, replay and media types or refuse them with source locations.

Decided 2026-12-17 (afk, /quest-afk): Add `--router` and optional `--webhooks` to select fully qualified constructors on `lock`, `check` and `openapi`. Keep standalone Serde locking unchanged. Verify consumer-specific handwritten behavior with resolved implementation fingerprints and live differential probes. The matching [139-route snapshot](https://github.com/moq-dev/moq.pro/commit/c7a376893791f5a28b34a0fbe6ea136002d3a25b) regenerates both reference documents byte for byte. Refresh them when moving to a newer consumer revision.

The complete registration now resolves the status and cookie helpers, raw header access, optional identity, flat merge-patch applications, external rate, and notice codecs. The snapshot refuses 19 untyped receipt responses. In a throwaway copy, typed signatures for those responses and seven selected webhook data writers exercised lock, check and emission. The assembled full and public documents matched route sets and success statuses. Operation IDs differed on 130 of 139 full and 108 of 114 public operations. Schema and webhook representations differed too. Repeat the comparison on real consumer declarations before measuring a cutover.

Implementation:
- **HTTP endpoint IR and `axum::Router` extraction:**
  - Extend `wire-ir` from [rust2-wire](/wire/README.md) with HTTP endpoints (method, path template, path/query/header/JSON request parameters, status-coded response schemas, error variants, and webhook contracts).
  - Walk `axum::Router` builder graphs (`.route(...)`, `.nest(...)`, `.merge(...)`, `get`/`post`/`put`/`patch`/`delete` method routers) from a named router constructor function, resolving handler signatures (`Path<T>`, `Query<T>`, `Json<T>` including thin wrapper extractors over `axum::Json`, `State<_>` ignored, `Extension<_>` ignored, `impl IntoResponse` / `Result<Json<T>, AppError>` / `(StatusCode, Json<T>)`).
  - Derive OpenAPI metadata cleanly with zero external config: derive `operationId` directly from the handler function name (using deterministic camelCase/module disambiguation so `moq.pro` renames any handler whose wire `operationId` differs, or uses an opt-in inline source marker next to the handler per `AGENTS.md`), `summary`/`description` from doc comments, `tags` from `.nest(...)` prefix or module path, and 4xx/5xx error response status codes + payload schemas by statically analyzing `AppError`'s `IntoResponse` match arms.
  - Refuse non-literal dynamic path strings or opaque, non-analyzable custom `FromRequest`/`IntoResponse` bodies with exact source spans.
- **OpenAPI 3.1 emitter and route compatibility checks:**
  - Emit deterministic, sorted OpenAPI 3.1 JSON covering both HTTP routes and declared webhook contracts.
  - Extend `wire.json` and `rust2-wire check` to cover route removals, method/path changes, added required request parameters, and response/error schema breaks with directional variance.
- **Verification and dogfooding:**
  - Differential test suite validating live fixture `axum` request/response JSON against emitted OpenAPI 3.1 schemas, plus compile-fail tests for dynamic routes and opaque extractors/responses.
  - Dogfood against `moq.pro/rs/api`. Verify complete `rust2-wire lock` and `check` runs for JSON API and webhook payloads against native serde. Require spanned refusals until then. Diff the generated OpenAPI 3.1 output against `openapi.public.json` (confirming parity across routes, operation names, schemas, and webhooks) and measure compile-CPU savings from dropping `utoipa` + `utoipa-axum`. The current API manifest has neither a direct `schemars` nor an `event` dependency. Check SDK and MCP selection by security requirements, stable operation IDs, default error codes and subscribed webhooks excluding audit-only events.

## Waiting

- moq-dev/moq.pro: [Expose typed receipt contracts, intentional operation names and webhook schema roots](https://github.com/moq-dev/moq.pro/issues/7035) so erased responses and consumer publication can be verified against freshly generated documents before cutover.

## Related

- [Generate TypeScript types and typed fetch client from rust-wire](/quest/m2/rust-wire-ts-client.md) - consumes this extracted `axum` + `serde` IR to generate TS clients
