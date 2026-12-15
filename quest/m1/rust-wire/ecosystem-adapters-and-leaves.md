# [M] Support ecosystem serde adapters and verify external leaf schemas

## Goal

Add compiler-resolved directional support for `chrono::serde::*`, `uuid::serde::*`, `serde_bytes`, `jiff::fmt::serde::*`, and `time::serde::{timestamp, iso8601}` adapters in `rust2-wire`, and differentially verify all external leaf schemas recognized in [lower.rs](/nightly/driver/wire/src/lower.rs) and [time.rs](/nightly/driver/wire/src/time.rs) against their pinned native Serde implementations.

Non-goals: matching adapter paths by name instead of compiler identity, weakening source-spanned refusals for unsupported or shadowed local functions, or coupling `moq` and `moq.pro` consumer verification (tracked in [moq-codecs-and-locks](/quest/m1/rust-wire/moq-codecs-and-locks.md) and [axum-openapi](/quest/m1/rust-wire/axum-openapi.md)).

## Plan

Per [PR #1712's scope decision](https://github.com/kixel-ai/rust2/pull/1712#issuecomment-7717935484), reuse [lock.rs](/nightly/driver/wire/tests/lock.rs)'s test-only differential validator (`Schema::validate_shape`) rather than adding a second schema engine, keeping all external leaf crates as strictly test-only fixture dependencies.

- **Differential external leaf verification and asymmetric fixes (`lower.rs`, `time.rs`, `wire/src/lib.rs`):**
  - Differentially test every external leaf recognized in [lower.rs](/nightly/driver/wire/src/lower.rs) and [time.rs](/nightly/driver/wire/src/time.rs)—`uuid::Uuid`, `url::Url`, `chrono::{DateTime, NaiveDate, NaiveDateTime}`, `jiff::{Timestamp, Zoned}`, `bytes::{Bytes, BytesMut}`, `serde_json::Value`, and `time::{Date, OffsetDateTime, PlainDateTime, PrimitiveDateTime, UtcDateTime, Time, UtcOffset, Duration, SignedDuration}`—against pinned native serializers and deserializers across valid, malformed, and boundary JSON values.
  - Use isolated fixture manifests for `time`'s `serde` vs `serde-human-readable` features so Cargo feature unification cannot mask either mode.
  - Fix asymmetric input-vs-output mismatches exposed by native Serde, specifically:
    - `bytes::Bytes` and `bytes::BytesMut` accepting both JSON strings and byte arrays on input (unlike `Vec<u8>`) while emitting byte arrays on output.
    - Human-readable `time::Date` (and any other `time` types whose deserializer retains tuple or alternate inputs) continuing to accept `[i32, u16]` tuple input alongside string input.
- **Compiler-resolved directional adapters ([adapters.rs](/nightly/driver/wire/src/adapters.rs)):**
  - Add directional support one compiler-resolved adapter family at a time with explicit input and output contracts for `chrono::serde::*`, `uuid::serde::*`, `serde_bytes`, `jiff::fmt::serde::*`, `time::serde::timestamp`, and `time::serde::iso8601` (including `option` submodules where provided).
  - Test each leaf both directly and through its adapter in the same fixture, and verify that an unrelated local function with a familiar name still fails with a source-spanned refusal.
- **Directional compatibility checks:**
  - Prove negative `rust2-wire check` failures for real narrowing and widening changes in both directions (including swapping a direct leaf and an adapter, replacing `Bytes` with `Vec<u8>`, and toggling `time`'s human-readable mode).

## Closes

- [#1848](https://github.com/kixel-ai/rust2/issues/1848)

## Related

- [Lock and differentially verify moq codecs in rust2-wire](/quest/m1/rust-wire/moq-codecs-and-locks.md) - moq handwritten codec and consumer lock verification
- [Extract axum routes to OpenAPI 3.1 with differential parity](/quest/m1/rust-wire/axum-openapi.md) - downstream axum and OpenAPI 3.1 extraction
