# [L] ELF CGU and surgical overlay splicing and early cutoff in vango

## Goal

On body-only edits to workspace crates (including hub crates like `moq-net`), `vango` bypasses downstream crate rebuilds and `lld` linking by splicing newly compiled `.o` code directly into the already-linked ELF executable (`moq-relay` or unified test binaries) in milliseconds, supporting both Track A (stock stable `rustc 1.98.1` whole-crate dirty-CGU splicing) and Track B (nightly `rustc-dev` 1-function surgical overlay splicing targeting 60x to 100x edit-to-run on 128k-LOC crates), alongside Track C (sound crate-level `.rmeta` early cutoff when upstream or fork `rustc` guarantees stable `DefIndex`/SVH).

Non-goals: silent miscompiles on structural/ABI edits (every ineligible edit or unresolved external symbol falls back loudly to a normal rebuild); forking `rustc`; replacing `vango`'s normal full-link lane for release builds or CI merge gates.

## Plan

Grounded in the 2026-12-09 live prototypes on stock stable `rustc 1.98.1` and pinned nightly `1.102`:

- **Why ELF splicing breaks the `.rmeta` `DefIndex`/SVH wall on stock `rustc`:** [fork.md](/quest/m4/fork.md) and [relink.md](/quest/m3/relink.md) showed that stock `rustc` cannot feed an updated `.rlib` to cached downstream `.rmeta` crates without hitting `E0460` / shifted `DefIndex`. At the ELF object level, `DefIndex` and SVH do not exist: only mangled symbol names and relocations exist.
- **Live prototype measurements (2026-12-09, Ryzen 9 9950X):**
  - **Track A (whole-crate dirty-CGU ELF64 splice on stock stable `rustc 1.98.1`):** on a 2-crate Rust workspace (`hub` -> `app`, calling `hub::compute` with `Vec`, `String`, `format!`, and sibling helpers), editing `hub::compute` recompiled only `hub` incrementally (`35.4 ms` wall / `41.1 ms` CPU, `2 / 16` dirty CGUs), skipped recompiling `app` and skipped `ld`/`lld` completely, spliced the dirty `.rcgu.o` directly into `app` (`19.1 ms` in Python; ~1 to 2 ms in Rust), and executed the patched binary cleanly.
  - **Track B (surgical 1-function overlay compile floor):** empty 1-fn `rustc --emit=obj` took `11.3 ms` on pinned nightly (`18.2 ms` on stable `1.98.1`), and compiling a 1-fn surgical overlay crate against `libkla.rlib` took **`28.9 ms` wall / `28.5 ms` CPU** (24.5x less CPU than incremental `kla` at `699 ms`, and 74.8x less than one-shot `moq-net` Tier 0 at `2,131 ms`).
- **Track A: Stock-`rustc` dirty-CGU -> ELF64 binary splicer (build first; works on stable `moq` `1.98.1`, `unsafe`, `tokio`, `async`, and all 6,447 `moq` tests):**
  - Realistic ceiling: `moq-net` itself still takes `~2.1 to 2.8s` on warm incremental Cargo ([bench/build/README.md](/bench/build/README.md)), so Track A tops out at `~2.5 to 3x` by skipping 6 to 8 downstream crates plus linking while de-risking the ELF splicer on stock stable `1.98.1` before Track B plugs into it.
  - Before splicing, run a sound eligibility guard beyond AST outline alone: reject changes to public signatures, struct/enum/union layouts, trait impls, `#[inline]` / generic / `const fn` / RPIT-returning items, or added/removed `#[test]` items; for `async fn` body edits (e.g. `Session::closed`), verify that the anonymous `Future`'s `size_of`, `align_of`, and drop-glue match the baseline binary (rejecting added/removed `.await` points or changed captured locals across `.await`).
  - Recompile only the edited crate incrementally (paired with [seeded-incremental](/quest/m1/vango/seeded-incremental.md) so even a fresh worktree's first edit is incremental) using stable symbol mangling (`-C symbol-mangling-version=v0` + pinned crate disambiguator), collect only dirty `.rcgu.o` files whose content hashes changed, and splice them against the pristine baseline executable (never stacking splices on splices):
    - Append new `PT_LOAD` segments (`R`, `RX`, `RW`), resolve x86-64 / AArch64 relocations against `.symtab`, `.dynsym`, `.rela.plt`, and `.rela.dyn` (with PIE-safe `GOTPCRELX` relaxation or non-PIE dev links), extend `.eh_frame_hdr` unwind search tables and DWARF line info so panics and backtraces work identically, and patch each replaced function entry with a jump trampoline.
    - Evaluate lifting or adapting MIT/Apache-2.0 `crates/rustd/src/splice.rs` from [rustd-spike](/quest/m1/vango/rustd-spike.md) (which already implements ELF x86-64/AArch64, Mach-O arm64, PE x86-64, DWARF, and unwind table extension).
    - **Soundness fallback:** if any dirty `.rcgu.o` references an external symbol absent from the baseline executable (e.g. a newly instantiated `std` generic) or fails a layout/outline/trampoline precondition (function `< 5` bytes), abort splicing loudly and run the normal `vango` rebuild+link path.
- **Track B: Surgical 1-function `extern_queries` overlay + ELF splice (nightly `rustc-dev`, targeting 50x to 100x on 128k-LOC crates like `moq-net`):**
  - Reuse the `extern_queries.{visibility, module_children, adt_def}` + `reachable_set` overlay engine from [dedup-lib-test](/quest/m1/vango/dedup-lib-test.md) to compile a minimal ~50-LOC overlay crate containing only the edited function(s) against the crate's already-compiled `.rlib` (~30 to 60 ms instead of parsing all 128k LOC of `moq-net`), and splice the resulting `.o` directly over the target symbol(s) in `moq-relay` or the unified test binary.
  - Design explicitly up front for the four Track B cliffs:
    1. **Orphan rule and symbol mangling:** an overlay crate has a different crate name/SVH, so it cannot write an inherent `impl Producer` for a `moq_net` type and its emitted symbol names will not match `moq_net`'s. Lower edited inherent/trait methods into free functions with explicit `self` receivers (or bypass orphan checks inside the driver) and remap each emitted overlay symbol onto the original baseline target symbol at splice time.
    2. **`async fn` layout parity:** an edited `async fn` body is spliceable only when the generated anonymous `Future` keeps identical `size_of`, `align_of`, and drop-glue against the baseline binary (no added/removed `.await` or changed locals held across `.await`); compare layout metadata and fall back on mismatch.
    3. **Inlining, generics, and `share-generics`:** splicing the defining crate's symbol leaves stale copies in downstream binaries if the edited function was `#[inline]`, MIR-inlined, or monomorphized into downstream crates. Gate splicing to non-generic, non-`#[inline]` items (compiling baseline dev/test builds with MIR inlining disabled where needed) and verify zero stale runs against `bench/build/moq-relay.sh`.
    4. **Toolchain split:** requires `rustc-dev` (nightly), while stable workspaces such as `moq` (`1.98.1`) stay on Track A seamlessly.
  - Verify differential output parity, panic/unwind parity, and backtrace parity against a full `cargo build` / `cargo test` on `kla` and `moq-net -> moq-relay` (`edit-sync` and `edit-async` scenarios in [bench/build/README.md](/bench/build/README.md)).
- **Track C: Sound crate-level `.rmeta` early cutoff:**
  - Retain the post-poll-first `moq-net` early-cutoff tracking: stock `.rmeta` holds on `0/15` (`async`) and `3/15` (`--no-default-features`), rising to `5/15` (`33.3%`, saving `56 to 72%` of `moq-relay` edit CPU) and `7/15` (`46.7%` / `77.8%` of API-preserving commits) under header-only stubs ([fork.md](/quest/m4/fork.md) / rust#158844). `vango` skips a dependent `.rmeta` rebuild only when upstream or fork `rustc` guarantees compatible `DefIndex`/SVH and linkable symbols.

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m1/vango/graph-and-cache.md) - provides the `vango` DAG scheduler and incremental artifact tracking
- [Single-binary test linking, coalescing, and pre-linked deps in vango](/quest/m1/vango/test-linking.md) - produces the baseline unified test binaries and per-target launch tables that the splicer patches

## Related

- [Canonical-mount seeded incremental across worktrees and Tailscale seed sync](/quest/m1/vango/seeded-incremental.md) - ensures the single edited crate compiles incrementally even on a fresh worktree's first edit
- [Eliminate duplicate lib and bin test compilation in vango](/quest/m1/vango/dedup-lib-test.md) - shares the reusable `extern_queries` private-visibility overlay engine used by Track B
- [Spike DioxusLabs/rustd on moq-relay, kla, and rust2](/quest/m1/vango/rustd-spike.md) - audits MIT/Apache-2.0 `crates/rustd/src/splice.rs` for direct reuse here
- [Run a changed moq function sooner](/quest/m2/warm-edit.md) - tracks the 100x `moq-net -> moq-relay` warm-edit benchmark target
- [Relink without rebuilding](/quest/m3/relink.md) - tracks upstream rustc/cargo early-cutoff flags
- [Waiting: a rustc fork](/quest/m4/fork.md) - records rustc-side cutoff evidence
