# [M] Lock the catalog and token claims codecs

## Goal

Include `hang::Catalog<E>` and `moq_auth::Claims` in directional wire locks without guessing their handwritten behavior. [The initial extraction PR](https://github.com/kixel-ai/rust2/pull/1712#issuecomment-7667732964) requires source-spanned refusals for both.

## Plan

Compare locks against native serialization and deserialization of the moq fixtures. Cover catalog version dispatch, strict decoding and extension fields in `rs/hang/src/catalog/root.rs`, and the map-only visitor in `rs/moq-auth/src/wire.rs` used by `Claims` through `try_from`. Include malformed payloads accepted by a naive field walk and prove incompatible changes fail `rust2-wire check`.

## Waiting

- Maintainer: How should these two handwritten contracts become extractable?
  - Move the wire representations to derived implementations in moq where differential tests prove parity (Recommended) - keeps the generic extractor small and requires coordination with moq
  - Verify custom codecs in rust2-wire - avoids consumer edits but must prove the version and visitor behavior without assuming it from field types

## Required

- [Extract serde schemas and check compatibility](/quest/m1/rust-wire/serde-and-lock.md) - provides the lock checker and refusal tests
