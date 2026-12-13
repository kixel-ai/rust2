# [L] Nightly surgical 1-function extern_queries overlay splicing in vango

## Goal

On toolchains shipping a matching `rustc-dev` component, compile only the edited function(s) of a large crate (such as 128k-LOC `moq-net`) as a ~50-LOC overlay crate via the per-toolchain `rustc_driver` in [`nightly/driver/vango`](/nightly/driver/vango/src/lib.rs) (`extern_queries.{visibility, module_children, adt_def}` + `reachable_set`) in ~30-60 ms and splice the resulting `.o` into the baseline executable via [vango-elf-splicing](/quest/m3/vango-elf-splicing.md), targeting 50x-100x edit-to-run on body-only edits while preserving exact visibility, panic, and backtrace parity.

Non-goals: requiring nightly `rustc-dev` on stock stable workspaces (which stay on Track A in [vango-elf-splicing](/quest/m3/vango-elf-splicing.md)), or forking `rustc`.

## Plan

Split from [vango-elf-splicing](/quest/m3/vango-elf-splicing.md) (Track B) in `m2` on 2026-12-10 so stock-`rustc` Track A lands first without blocking on nightly `rustc_private`.

Grounded in the 2026-12-09 prototype (`28.9 ms` wall / `28.5 ms` CPU compiling a 1-fn overlay against `libkla.rlib`, 24.5x less CPU than incremental `kla` and 74.8x less than one-shot `moq-net` Tier 0):

- Reuse the separate per-toolchain `rustc_driver` binary in [`nightly/driver/vango`](/nightly/driver/vango/src/lib.rs) and splice through [vango-elf-splicing](/quest/m3/vango-elf-splicing.md), recording every overlay `.o` digest in `applied_patch_digests`. Never apply a non-test `lib` overlay onto a separate `lib --test` unit's symbols: compile a separate overlay per patched unit with its own `cfg`/deps or fall back to Track A / full rebuild for `--test`.
- Address all five Track B cliffs upfront:
  1. **Orphan rule and symbol mangling:** lower edited inherent/trait methods into free functions with explicit `self` receivers (or bypass orphan checks in the driver) and remap emitted overlay symbols onto the original baseline symbols at splice time.
  2. **Original module visibility enforcement:** enforce item/field/constructor visibility relative to the edited function's defining module inside the parent crate (falling back to full compilation otherwise) so illegal private accesses are rejected identically to stock `rustc`.
  3. **Downstream-compiled coroutines, inlining, generics, and line shifts:** reuse Track A's baseline link provenance and line-shift guards (disabling MIR inlining on baseline dev/test builds where needed).
  4. **No duplicated statics & architecture-aware veneers:** share Track A's baseline static resolution and trampoline veneer checks.
  5. **Toolchain split:** activate only when matching `rustc-dev` is present; stable workspaces stay on Track A.
- Verify differential output, visibility-error, panic/unwind, and backtrace parity against `cargo build`/`cargo test` on `kla` and `moq-net -> moq-relay` (`edit-sync` and `edit-async` in [bench/build/README.md](/bench/build/README.md)).

## Hosts

- linux - ELF64 splicing and `bench/build` perf counters require Linux

## Required

- [Stock-rustc ELF dirty-CGU binary splicing in vango](/quest/m3/vango-elf-splicing.md) - provides the ELF64 splicer, provenance guards, and launch-table invalidation

## Related

- [Measure optimized non-release library test overlays in vango](/quest/m3/vango-dedup-lib-test.md) - measures widening the existing `nightly/driver/vango` overlay to optimized non-release libraries
