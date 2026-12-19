# [M] Measure shared-core LTO across the per-language binding shims

## Goal

Measure whether compiling and LTO-optimizing the core Rust library once per `(target, feature-variant)` pair, then linking the thin per-language shims (Python, JVM, C, static) against it, cuts the binding package matrix's fat-LTO time without growing shipped artifacts or slowing them.

Non-goals: ThinLTO or job splitting (measured in [ffi-release-lto-time](/quest/m1/ffi-release-lto-time.md)).

## Plan

Decided 2026-12-19 (maintainer, `/quest-run`): ✅ defer this 2026-12-12 arm from [ffi-release-lto-time](/quest/m1/ffi-release-lto-time.md) until Python and Kotlin direct glue land, then measure it against their glue boundaries (rejected: measure now against today's boundaries; drop the arm).

- Baseline from the 2026-12-12 study: mixed Windows spends 43.7 min across `all` Python/JVM/C glue LTO and 17.0 min across `default` Python/JVM; mixed Apple spends 31.2 min across `all` Python/JVM and 14.2 min across `default` Python/JVM ([two-variant measurements](/bench/ffi/release-lto.md)).
- Re-measure that baseline on the direct-glue boundaries first, then the shared-core arm, reporting build CPU, wall time, shipped binary size, and binding throughput, and preserving the byte-for-byte rebuild check.

## Required

- [Python direct glue](/quest/m1/ffi-boundary/python-direct-glue.md) - sets the Python glue boundary this arm measures
- [Kotlin direct glue](/quest/m1/ffi-boundary/kotlin-direct-glue.md) - sets the JVM glue boundary this arm measures

## Related

- [ffi-release-lto-time](/quest/m1/ffi-release-lto-time.md) - measured the mixed baseline, ThinLTO, and job splits
