# [M] Extract serde wire schemas and enforce wire.json compatibility lock

## Goal

Build `rust2-wire` with a standalone stable wire IR and lock checker and a thin nightly driver over `rust2-driver` / `rust2-driver-launch` to extract stock Rust `serde` types with zero schema-macro annotations (`schemars`, `utoipa`), emit a canonical `wire.json` schema lockfile, and enforce directional backward-compatibility checks (`rust2-wire check`) covering `moq` wire structs (`hang` catalog, `moq-json`, `moq-auth`) and `moq.pro` API/webhook payload types.

Non-goals: `axum::Router` route extraction and OpenAPI 3.1 emission (split to [axum-openapi](/quest/m1/rust-wire/axum-openapi.md) while `moq.pro` decouples runtime RBAC/audit from `utoipa`), TypeScript client generation (deferred to [rust-wire-ts-client](/quest/m2/rust-wire-ts-client.md)), guessing schemas for opaque manual `Serialize`/`Deserialize` impls (refuse with a source span), or external schema config files.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`):
- ✅ Split `rust-wire` in `m1` so zero-config `serde` extraction + directional `wire.json` compatibility locking lands first here, while `axum` -> OpenAPI 3.1 emission and `utoipa` replacement follow in [axum-openapi](/quest/m1/rust-wire/axum-openapi.md) after `moq.pro` decouples runtime RBAC/audit policy from `utoipa` OpenAPI extensions ([moq-dev/moq.pro#6406](https://github.com/moq-dev/moq.pro/issues/6406)) (rejected: coupling `rust-wire` to app-specific OpenAPI `x-*` RBAC policy extensions; keeping a single monolithic quest that breaks `moq.pro` auth).

Decided 2026-12-12 (maintainer, /quest-run): Build a standalone stable wire IR and lock diff in the root workspace, with a thin nightly driver on `rust2-driver` / `rust2-driver-launch` only. Rejected reuse of `rust2-extract`, `rust2-ir` and `ffi/src/lock.rs` because it couples wire contracts to FFI internals and CI lanes.

Implementation:
- **Standalone wire IR and lock diff (`wire/`):**
  - Wire the stable crate and `nightly/driver/wire/` into `sh/dispatch.sh` and `flake.nix` (including the nightly source set and CLI package). Editing either crate alone must leave the FFI and TS lanes idle.
  - Represent JSON/wire data shapes cleanly: primitives, integer widths/signedness, strings, byte encodings, optional omitted fields vs explicit `null`, structs, externally/internally/adjacently/untagged enums, maps, tuples, newtypes, and doc comments, structured so [axum-openapi](/quest/m1/rust-wire/axum-openapi.md) and [rust-wire-ts-client](/quest/m2/rust-wire-ts-client.md) reuse it unchanged.
  - Infer output from `Serialize`, input from `Deserialize`, and check both independently when both exist. Track `required_on_serialize`, `required_on_deserialize` and nullability separately. For example, `Option<T>` without a skip predicate writes a key even for `None`, while a missing key reads as `None`.
- **Zero-config extraction:**
  - Run `Invocation::detect` with `Wrap::Workspace`. Identify serde derives from the trait impl, `is_automatically_derived` and the outer derive expansion from `serde_derive`. Collect the transitive graph from selected roots. Preserve each workspace crate's serde helper attributes in a sidecar tied to that compilation since upstream `.rmeta` lacks them. Refuse an unvisited external type outside the known leaf table at its use site.
  - Handle directional `rename`, `rename_all`, `rename_all_fields`, `alias`, `tag`, `content`, `untagged`, `other`, `deny_unknown_fields`, `flatten`, `default`, `skip`, `skip_serializing`, `skip_deserializing`, `skip_serializing_if` and `transparent`. Resolve `from` / `try_from` for input and `into` for output. Treat `bound` and `crate` as derive metadata.
  - Distinguish direct JSON leaves (UUID, URL, chrono, time, jiff and `bytes::Bytes` as a byte array) from resolved `with`, `serialize_with` and `deserialize_with` adapters (HTTP status via `http_serde::status_code`, RFC 3339, base64 and hex). Verify each representation against its active features. Refuse unknown adapters, unsupported attributes and opaque manual impls at their source spans.
- **Canonical `wire.json` and `rust2-wire check`:**
  - Sort unordered collections, preserve semantic order such as untagged variant priority, and keep source locations out of the lock. Resolve diagnostics against live source spans.
  - Accept old inputs and emit only outputs old consumers understand. Check enum and field additions in each direction, including catch-all variants and unknown-field policy. Fail removals, renames, type tightening, tag changes and wire format changes with source spans.
- **Verification and dogfooding:**
  - Differential test suite: serialize/deserialize Rust fixture values with `serde_json` and validate every payload against the extracted wire schema (covering tag/rename/flatten/optional/null/newtype semantics), plus negative compile-fail tests proving unsupported constructs error with source spans and compatibility tests proving directional enum/field breaks fail `rust2-wire check`.
  - Dogfood on `moq`'s `hang` catalog, `moq-json`, and `moq-auth` wire structs plus `moq.pro`'s JSON/webhook payload structs.

[Delegated decisions for morning review](https://github.com/kixel-ai/rust2/pull/1712#issuecomment-7667732964):
- ✅ Lock all module-level serde derives in selected targets, retaining type parameters. Public-only roots miss `moq-json`'s private `Header<T>` and `Op<T>` frames.
- ✅ Require successful locks for supported derives and spanned refusals for opaque codecs. Rejected requiring top-level locks for `hang::Catalog` and `moq_auth::Claims` here. [Lock both payloads](/quest/m1/rust-wire/catalog-and-claims.md) separately.

## Waiting

- Maintainer: What should a mixed target produce? The same `moq-auth` library unconditionally compiles the derived `Algorithm` and the opaque `Claims`. Failing the whole extraction leaves no lock for `Algorithm`, while writing a partial lock risks treating it as complete.
  - Keep lock and check atomic, testing supported roots independently in the extraction tests (Recommended) - preserves fail-closed CLI behavior but the mixed library gets no usable lock until all roots are supported
  - Add a separately named per-root export for supported contracts - makes those locks usable immediately while keeping the whole-target command strict, at the cost of a new public interface
- Maintainer: What does input compatibility promise for `try_from`? In `moq-auth/src/rate.rs`, `Rate` derives through `u64` but only accepts 1 through 2^53 - 1. Tightening that range leaves the conversion type unchanged.
  - Lock the intermediate representation and explicitly identify unverified conversion checks (Recommended) - supports structural comparison without claiming to verify application validation
  - Refuse fallible conversions unless their accepted domain is proven - preserves a full input guarantee but requires analysis beyond resolving the conversion type

## Related

- [Unify rustc_private driver plumbing and shared MIR reachability walker](/quest/m1/driver-unify.md) - shared driver launch/sysroot plumbing (`rust2-wire` does not need the MIR reachability walker and builds directly on `rust2-driver` / `rust2-driver-launch`)
- [Extract axum routes to OpenAPI 3.1 with differential parity](/quest/m1/rust-wire/axum-openapi.md) - builds HTTP route extraction and OpenAPI 3.1 emission on this wire IR
- [Generate TypeScript types and typed fetch client from rust-wire](/quest/m2/rust-wire-ts-client.md) - post-v1 TS backend over this wire IR
