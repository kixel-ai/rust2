# [S] Watch TypeScript and safety libraries for new Rust-like patterns

## Goal

Periodically review new releases of TypeScript (`tsc` 7.x+) and prominent TypeScript safety libraries (`Effect-TS`, `neverthrow`, `oxide.ts`, `ts-pattern`, `arktype`, `oxlint`, `typescript-eslint`, and any newly emerging packages) to identify new type-system tricks, resource-management patterns, or zero-`as` runtime helpers worth borrowing for `@rust2/std`, `rust2-ts`, and `rust2-ffi`'s TypeScript bindings.

Non-goals: adopting third-party runtime dependencies inside `@rust2/std` or `rust2-ts` (keep zero external runtime dependencies), or rewriting working surfaces for minor ergonomic churn.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ add a recurring quarterly watch in `m3` so `@rust2/std`, `rust2-ts`, and `rust2-ffi` stay current with TypeScript language additions and safety-library techniques (rejected: one-off brainstorm with no follow-up).

- **What each run checks:**
  - TypeScript release notes since the last run (type narrowing, `using` / explicit resource management, variance, `NoInfer`, template-literal / numeric types, control-flow analysis, `tsc` diagnostics).
  - Major/minor releases and patterns in `Effect-TS` (`Scope`, `Brand`, `Schema`, `Effect.gen`), `neverthrow` / `oxide.ts` / `byethrow`, `ts-pattern`, `arktype`, `oxlint` / `typescript-eslint` resource-disposal lints, and any newly prominent TS safety libraries.
- **What each run delivers and carries forward:**
  - Evaluate candidate ideas against [AGENTS.md](/AGENTS.md)'s rules (safety, exact semantics, and avoiding refusals first) and [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md)'s TypeScript surface constraints (zero `as` casts for callers, zero experimental flags, zero external runtime dependencies).
  - File GitHub issues (or record concrete follow-up proposals in the PR) for ideas that meaningfully close a safety gap or simplify `@rust2/std` / `rust2-ts` / `ts-disposable-lint`, noting checked versions and dates in the PR body.
  - **Next run & gating:** create the next run in `quest/m3/ts-ecosystem-watch.md` in the same PR with `## Scheduled` set 3 months forward from the completion date (carrying forward the last-checked release versions in `## Plan`).
  - **When recurrence ends:** stop rescheduling once `@rust2/std` and `rust2-ts` reach a frozen 1.0 surface or if `rust2-ts` is retired after [the WASM gate](/quest/m2/wasm/README.md).

## Scheduled

- 2027-03-04 - first quarterly review, 3 months after the 2026-12-04 baseline survey

## Related

- [TypeScript 7.0 native surface](/quest/m1/ffi-native-surfaces/ts.md) - implements the 2026-12-04 baseline patterns
- [Ship a no-floating-disposable lint rule](/quest/m1/ffi-native-surfaces/ts-disposable-lint.md) - covers resource-disposal linting
