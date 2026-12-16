# [L] Lock and differentially verify moq codecs in rust2-wire

## Goal

Finish the `hang` slice. Support the reusable codec patterns used by `Catalog<E>`, then generate and differentially verify the complete directional `wire.json` lock for pinned `hang` against native Serde without regressing wire validation invariants.

Non-goals: guessing arbitrary handwritten `Visitor` bodies (keep source-spanned refusals and atomic lock preservation while any required codec is opaque), rewriting `Catalog` or `Claims` in `moq` to plain derives at the cost of duplicate-key/version/map-only/pattern checks, or `axum` OpenAPI extraction (tracked in [axum-openapi](/quest/m1/rust-wire/axum-openapi.md)).

## Plan

Decided 2026-12-14 (maintainer, `/quest-import` for `#1847`):
- ✅ **Hybrid approach**: add targeted `rust2-wire` support for the reusable patterns these crates need (`#[serde(remote)]`, `serde::de::IgnoredAny`, map-only struct decoding and inline verified-contract boundaries for handwritten codecs, and skipping or scoping non-wire internal helper visitors such as `moq-json`'s `strict::Key` and `hang`'s `Strict`) plus minimal non-regressing cleanups in `moq-dev/moq` (moving `strict::Key` and `Strict` function-local, filed as [moq-dev/moq#11969](https://github.com/moq-dev/moq/issues/11969)), then generate and differentially verify complete `wire.json` locks for pinned `hang`, `moq-auth`, and `moq-json` (rejected: rewriting `Catalog`/`Claims` to plain derives in `moq`, which would regress duplicate-key rejection, version probing, map-only decoding, and reserved-key/pattern checks; teaching `rust2-wire` to prove arbitrary handwritten visitors directly; closing or deferring).

Decided 2026-12-15 (maintainer, `/quest-back` + pre-start `quest advise`):
- ✅ Split implementation per crate starting with `moq-json` (keeping opaque manual roots for `hang` and `moq-auth` out of the first PR; rejected: landing all three crates and their opaque manual roots in one combined PR).

Completed the `moq-json` slice. The [pinned lock](/nightly/driver/wire/tests/data/moq-json/wire.json) covers `Header<T>` and `Op<T>` in both directions. [Native Serde tests](/nightly/driver/wire/tests/lock/moq.rs) cover positional input, omitted and null fields, generic payloads and compatibility edits. [The upstream fix](https://github.com/moq-dev/moq/pull/11973) uses `DeserializeSeed` for `strict::Key`, so module-level manual codecs still fail extraction.

Completed the `moq-auth` slice. The [full library lock](/nightly/driver/wire/tests/data/moq-auth/wire.json) and [native differential](/nightly/driver/wire/tests/lock/auth.rs) cover `Claims`, `Scope`, and `Grant`, including legacy input, subtree patterns, rate objects, map-only decoding and present options. [Regeneration instructions](/wire/README.md) include the pinned source checks and incompatible edits.

Remaining implementation for `hang`:
- Support `#[serde(remote = "...")]` in [the driver](/nightly/driver/wire/src/lower.rs) so remote derives like `Wire<E>` lower for their target `Catalog<E>` when delegated by `Serialize`/`Deserialize`.
- Model `deserialize_object`, `deserialize_some`, and `NotNull<T>` with object-only input and absent versus explicit null. Extend the verified contract boundary to version-probed decoding, `serialize_ext` reserved-key checks and `deserialize_entries`/`serialize_entries`.
- Generate the complete pinned library lock twice, check unchanged and incompatible edits in both directions, and compare to native Serde for root and entry version dispatch, duplicate keys and extension fields. Keep opaque codec failures source-spanned and existing locks intact.

## Closes

- [#1847](https://github.com/kixel-ai/rust2/issues/1847)

## Related

- [Extract axum routes to OpenAPI 3.1 with differential parity](/quest/m1/rust-wire/axum-openapi.md) - downstream HTTP/OpenAPI consumer over the same wire IR
