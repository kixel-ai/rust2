# [M] Benchmark value-node .as_ref() vs call-scoped views for non-escaping sync &T parameters

## Goal

Measure one-off synchronous calls taking non-escaping `&str`, `&[u8]`, `&Record`, and `&[T]` parameters in `bench/ffi` comparing `values.md`'s heap-allocated value-node `.as_ref()` against call-scoped borrowed views (which allocate no lender node when rustc's region constraints tie no return or future lifetime to the parameter), publish the report under `bench/ffi/`, and settle whether to amend `ffi-refs` round 3 before the six non-C bindings migrate onto `std_ref`.

Non-goals: changing escaping borrows (where rustc ties the parameter's lifetime to a return or future), changing `&mut T` value parameters, or migrating the non-C bindings in this PR.

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` in `rust2`):
- ✅ **Spike before amending `ffi-refs` round 3:** benchmark real value-node `.as_ref()` (including allocation, crossing, and release) against call-scoped views for one-off synchronous non-escaping `&str`, `&[u8]`, `&Record`, and `&[T]` calls rather than amending round 3 on intuition or locking all six non-C bindings into heap nodes blindly (rejected: amending round 3 immediately without measurement; keeping round 3 strict unconditionally).
- ✅ **Gate `ffi-native-surfaces/*`, not `values.md`:** run this spike after [values](/quest/m1/ffi-refs/values.md) lands so it benchmarks the real C value-node runtime (which escaping borrows and `&mut T` require regardless) rather than a throwaway model, while settling the parameter rule before C++, Swift, Go, Kotlin, Python, and TypeScript lock their `std_ref` surfaces (rejected: blocking `values.md` itself on a throwaway spike).

Deliverables:
- Prototype call-scoped views for non-escaping sync `&str`, `&[u8]`, `&Record`, and `&[T]` alongside `values.md`'s value-node `.as_ref()` in a throwaway benchmark harness over `bench/ffi`.
- Measure wall time, CPU time, instruction counts (`just ffi count`), and heap allocations for both one-off calls and multi-call reuse (where a single `.as_ref()` node is amortized across N calls) in C plus at least one managed binding projection (following `bench/ffi/refs.md` and `bench/ffi/rs.md`).
- Evaluate the signature ergonomics and soundness implications for each language (single signature accepting both `Ref<T>` and call-scoped view vs strict `Ref<T>`, ensuring no call-scoped null-lender `std_ref` can escape a synchronous call).
- Write the report under `bench/ffi/` (linked from `bench/ffi/README.md`) and surface the final choice to the maintainer in the PR pick/review so `ffi-native-surfaces/*` proceed with one settled rule.

## Required

- [values](/quest/m1/ffi-refs/values.md) - provides the real C value-node `.as_ref()` runtime to benchmark against call-scoped views
