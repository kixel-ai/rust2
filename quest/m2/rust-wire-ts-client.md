# [M] Generate TypeScript types and typed fetch client from rust-wire

## Goal

Add a TypeScript backend to `rust2-wire` over the shared wire IR from [serde-and-lock](/quest/m1/rust-wire/serde-and-lock.md) and [axum-openapi](/quest/m1/rust-wire/axum-openapi.md), emitting strict TypeScript types (zero `any`, matching `serde`'s exact JSON representation including tagged/adjacently-tagged/untagged enums and optional vs nullable fields) and a minimal typed `fetch` client (returning typed `Result` / status-discriminated responses with `AbortSignal` support) directly from Rust `serde` + `axum` code with zero intermediate OpenAPI codegen step.

Non-goals: replacing OpenAPI 3.1 emission (which stays for external API consumers and docs), pulling in runtime schema-validation libraries (Zod/Valibot) by default, or duplicating `rust2-ffi`'s in-process WASM/Node binding surface.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`): ✅ land `serde` + `wire.json` lock ([serde-and-lock](/quest/m1/rust-wire/serde-and-lock.md)) and `axum` -> OpenAPI 3.1 ([axum-openapi](/quest/m1/rust-wire/axum-openapi.md)) first in `m1`, then add direct TypeScript types and a minimal typed `fetch` client over the same IR in `m2` so `moq.pro` frontends consume Rust API types directly without a second OpenAPI-to-TS generator (rejected: TS-only skipping OpenAPI).

Implementation:
- **TypeScript type emitter:**
  - Emit strict `.ts` / `.d.ts` definitions compatible with `isolatedDeclarations` and `erasableSyntaxOnly` (TypeScript 7.0 / `tsgo`).
  - Match `serde_json` representation exactly: struct field renames, optional omitted fields vs explicit `null`, externally/internally/adjacently/untagged discriminated unions, newtypes, and fixed-size tuples.
- **Typed `fetch` client emitter:**
  - Generate one lightweight typed client per extracted `axum::Router`, interpolating path/query parameters safely, setting `Content-Type: application/json`, passing `AbortSignal` and custom headers/base URL, and returning a discriminated status/body result covering declared success and `AppError` variants without throwing untyped `any`.
- **Verification:**
  - Differential round-trip tests executing the generated TypeScript client against a live fixture `axum` server in Node/Bun (verifying serialization, deserialization, error variants, and cancellation) plus `tsc` compile-fail tests proving mismatched field names, missing required fields, or unhandled error variants fail type-checking.

## Required

- [Extract axum routes to OpenAPI 3.1 with differential parity](/quest/m1/rust-wire/axum-openapi.md) - provides `rust2-wire`'s shared `serde` + `axum` IR and fixture suite
