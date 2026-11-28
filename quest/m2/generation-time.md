# [L] Shorten the edit to usable generated output

## Goal

A Rust edit reaches a working FFI caller, TypeScript caller, or checked Lean
translation sooner. Measure each independently and aim for 100× under the
[performance plan](/quest/README.md#plan).
For each route, finish at 100× or after shipping the worthwhile gain and
measuring which stage still determines the time to usable output.

## Plan

Use the [FFI stand-in](/bench/ffi/README.md), a supported moq codec in
[rust2-ts](/ts/README.md), and the translated [Lean route algebra](/driver/lean/README.md).
Replay a private body edit and a public signature change on each. Time from
source edit through the consumer's first correct result, including compiling
and linking the FFI library or checking and replaying the Lean output. Report
cold setup separately from repeat edits and attribute wall time to checking
Rust, emitting files, and building or checking them downstream.

Prototype reuse at the stage that dominates. A private edit can leave every
declaration intact while changing behavior that the caller must see. Compare
the warm result with a clean generation and the native Rust outcome, and check
that a caller of an obsolete signature fails. The proof of reuse includes
edits in a dependency when the reused output depends on it.
