# [L] Lock and differentially verify moq codecs in rust2-wire

## Goal

Add targeted `rust2-wire` support for the reusable codec patterns used by `moq`'s `hang` (`Catalog<E>`) and `moq-auth` (`Claims`, `Scope`, `Grant`), then generate and differentially verify complete directional `wire.json` locks for both remaining pinned crates against native Serde without regressing wire validation invariants.

Non-goals: guessing arbitrary handwritten `Visitor` bodies (keep source-spanned refusals and atomic lock preservation while any required codec is opaque), rewriting `Catalog` or `Claims` in `moq` to plain derives at the cost of duplicate-key/version/map-only/pattern checks, or `axum` OpenAPI extraction (tracked in [axum-openapi](/quest/m1/rust-wire/axum-openapi.md)).

## Plan

Decided 2026-12-14 (maintainer, `/quest-import` for `#1847`):
- ✅ **Hybrid approach**: add targeted `rust2-wire` support for the reusable patterns these crates need (`#[serde(remote)]`, `serde::de::IgnoredAny`, map-only struct decoding and inline verified-contract boundaries for handwritten codecs, and skipping or scoping non-wire internal helper visitors such as `moq-json`'s `strict::Key` and `hang`'s `Strict`) plus minimal non-regressing cleanups in `moq-dev/moq` (moving `strict::Key` and `Strict` function-local, filed as [moq-dev/moq#11969](https://github.com/moq-dev/moq/issues/11969)), then generate and differentially verify complete `wire.json` locks for pinned `hang`, `moq-auth`, and `moq-json` (rejected: rewriting `Catalog`/`Claims` to plain derives in `moq`, which would regress duplicate-key rejection, version probing, map-only decoding, and reserved-key/pattern checks; teaching `rust2-wire` to prove arbitrary handwritten visitors directly; closing or deferring).

Decided 2026-12-15 (maintainer, `/quest-back` + pre-start `quest advise`):
- ✅ Split implementation per crate starting with `moq-json` (keeping opaque manual roots for `hang` and `moq-auth` out of the first PR; rejected: landing all three crates and their opaque manual roots in one combined PR).

Completed the `moq-json` slice. The [pinned lock](/nightly/driver/wire/tests/data/moq-json/wire.json) covers `Header<T>` and `Op<T>` in both directions. [Native Serde tests](/nightly/driver/wire/tests/lock/moq.rs) cover positional input, omitted and null fields, generic payloads and compatibility edits. [The upstream fix](https://github.com/moq-dev/moq/pull/11973) uses `DeserializeSeed` for `strict::Key`, so module-level manual codecs still fail extraction.

Remaining implementation for `hang` and `moq-auth`:
- **Reusable codec patterns in [wire](/wire/src/lib.rs) and [the wire driver](/nightly/driver/wire/src/lower.rs):**
  - Support `#[serde(remote = "...")]` in `lower.rs` so remote derives like `hang`'s `Wire<E>` lower cleanly for their target `Catalog<E>` when delegated by `Serialize`/`Deserialize`.
  - Recognize `serde::de::IgnoredAny` in `lower.rs` (used by `moq-auth`'s `Claims::{iss, sub}` under `#[serde(skip_serializing)]`) as an input-only ignored-value schema without affecting emitted output.
  - Model map-only struct decoding (such as `moq-auth`'s `wire::Object<T>` using `deserialize_map` + `MapAccessDeserializer` and `hang`'s `deserialize_object`/`deserialize_some` rejecting positional arrays) and non-null present-option adapters (`moq-auth`'s `present`, `hang`'s `NotNull<T>`), using `Layout::Object` for map-only readers and distinguishing absent keys from explicit `null`.
  - Add a compiler-resolved inline verified-contract boundary for the remaining handwritten codecs (`Catalog<E>` version-probed decoding and `serialize_ext` reserved-key checks; `hang`'s `deserialize_entries`/`serialize_entries`; `moq-auth`'s `seconds`, `revalidate`, and `alias::{Role, List, Publish}` subtree-pattern and rate-object codecs) so emitted and accepted shapes are modeled explicitly rather than guessed, while unverified manual impls still fail with source spans and leave existing locks untouched.
- **Pinned `moq` end-to-end locks and differential verification:**
  - Generate complete `wire.json` locks for pinned `hang` and `moq-auth`, rerun `rust2-wire lock` to confirm deterministic output, and run `rust2-wire check` on unchanged crates and deliberately incompatible request and response edits in both directions.
  - Independently cross-check serialized outputs and accepted/rejected inputs against native Serde for both crates, covering `Catalog<E>` root and entry version dispatch, duplicate-key rejection, and extension fields, plus `Claims`, `Scope`, and `Grant` legacy `put`/`get` vs `publish`/`subscribe`, array-vs-object rejection, and explicit `null` rejection, without treating input aliases or legacy forms as emitted shapes.
  - Keep negative tests verifying source-spanned refusals and atomic lock preservation whenever any required codec is opaque.

## Closes

- [#1847](https://github.com/kixel-ai/rust2/issues/1847)

## Related

- [Extract axum routes to OpenAPI 3.1 with differential parity](/quest/m1/rust-wire/axum-openapi.md) - downstream HTTP/OpenAPI consumer over the same wire IR
