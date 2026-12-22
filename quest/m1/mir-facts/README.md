# Proven MIR facts pay off in the bindings

## Goal

Every fact the export proves about a function or type (`no_block`, `no_foreign_callback`, `trivial_drop`) is used wherever it saves a binding time, cannot be lost without the author noticing, and is tested for being wrong.

Non-goals: SMT solvers over MIR, a rustc fork, generating bindings from MIR bodies, erasing panic checks from the Rust itself ([#2096](https://github.com/kixel-ai/rust2/issues/2096)), and Kotlin's status-returning fast calls ([kotlin-direct-glue](/quest/m1/ffi-boundary/kotlin-direct-glue.md)).

## Plan

Decided 2026-12-21 (maintainer, `/quest-plan`):
- ✅ Facts feed glue; types keep generating the bindings (rejected: one MIR backend for every target).
- ✅ Panic and allocation proofs are not glue optimizations. A panic already aborts at the boundary, so proving its absence removes no per-call work.
- Decided 2026-12-22 (maintainer): no panic lints either. `rust2-pure` is deleted, since it found no real panic bug in moq-net, kuic or rind (rejected: keep it paused; continue with one engine shared with the facts).
- Rejected on measurement: `#cgo noescape` and `#cgo nocallback`. On go1.27.4 (Ryzen 9 9950X, median of 6 runs of 3M calls) both together took a call passing a Go status pointer from 26.5 to 22.3 ns and removed its one allocation, `noescape` alone changed nothing, and `nocallback` alone made a plain getter about 1 ns slower. The glue already keeps the status on the C side, so few calls would gain.
