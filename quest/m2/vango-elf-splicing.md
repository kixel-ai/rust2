# [M] Stock-rustc ELF dirty-CGU binary splicing in vango

## Goal

On body-only edits to workspace crates (including hub crates like `moq-net` on stock stable `rustc 1.98.1`), `vango` bypasses downstream crate rebuilds and `lld` linking by recompiling only the edited crate incrementally and splicing its dirty `.rcgu.o` code directly into the already-linked ELF executable (`moq-relay` or unified test binaries) in milliseconds, lifting `DioxusLabs/rustd`'s MIT/Apache-2.0 `splice.rs` as [its spike](/bench/build/README.md#rustd) recommends, and falling back loudly on any structural/ABI edit.

Non-goals: nightly `rustc_private` 1-function surgical overlays (split to [vango-surgical-overlay](/quest/m2/vango-surgical-overlay.md)), `.rmeta` early cutoff (owned by [relink](/quest/m3/relink.md) and [fork](/quest/m4/fork.md)), silent miscompiles, forking `rustc`, or replacing full links on CI merge gates.

## Plan

Decided 2026-12-09 and 2026-12-10 (maintainer, `/quest-plan` in `rust2`): ✅ move ELF splicing out of `m1/vango/` into `m2`, drop duplicate Track C (which created a cycle with [fork.md](/quest/m4/fork.md) and duplicated [relink.md](/quest/m3/relink.md)), split nightly Track B into [vango-surgical-overlay](/quest/m2/vango-surgical-overlay.md), and require the rustd spike so `splice.rs` reuse is settled before writing a splicer from scratch.

Grounded in the 2026-12-09 live prototype on stock stable `rustc 1.98.1` (`hub -> app`, `35.4 ms` incremental compile + `19.1 ms` Python / ~1-2 ms Rust splice; realistic ceiling on `moq-net` is ~2.5-3x by skipping 6-8 downstream crates and linking):

- **Lift rustd's splicer ([verdict](/bench/build/README.md#rustd), 2026-12-10: borrow the splicer only):** copy `crates/rustd/src/splice.rs` and `splice/debug.rs` from rustd [`ebcd234`](https://github.com/DioxusLabs/rustd/commit/ebcd234a02f769e380875b8b80e18164bba1b353) under its MIT license with attribution (only `object`, `memmap2`, `anyhow`, and `rustc-hash`; no rust-analyzer). It already appends code, constants, unwind frames, `.eh_frame_hdr`, load-time relocations, and DWARF lines in new segments, jumps from each replaced global function's entry, writes a no-larger changed static in place, undoes the last splice before each one, and refuses thread-local data, unknown relocation types, too-short functions, and duplicate symbols. Drop its first-patch (`baked`) assumption, which belongs to rustd's link. Do not port `outline.rs`: it rides on rust-analyzer's HIR and counts generic and `#[inline]` bodies as unseen, which is wrong over rustc; the eligibility rules below are vango's classifier.
- **Sound eligibility and downstream-instantiation guard (fall back loudly on any violation):**
  1. Reject edits to public signatures, struct/enum/union layouts, trait impls, statics/consts, `#[inline]` / generic / `const fn` / RPIT-returning items, or added/removed `#[test]` items.
  2. Handle `async fn` and closure bodies like generics: splice only when baseline link symbol provenance proves the target function and any edited coroutine resume symbol are defined exclusively by the edited crate's objects (never instantiated downstream) AND coroutine `Future` layout (`size_of`, `align_of`) and drop-glue parity match the baseline (keeping a new local alive across `.await` changes layout/drop behavior even when signature and provenance match). Reject `async fn` edits and fall back to a normal rebuild whenever layout/drop-glue parity cannot be proven (including stable Track A where coroutine layout metadata is absent, or any coroutine polled downstream).
  3. Reject a splice if the edit shifts source line numbers above any downstream-instantiated generic, `#[inline]`, or coroutine item unless verification proves zero affected downstream spans (`line!()` literals) changed.
- **Baseline-relative dirty set and ELF64 patching:**
  - Recompile only the edited crate incrementally (paired with [seeded-incremental](/quest/m1/vango/seeded-incremental.md)) using `-C symbol-mangling-version=v0` + pinned crate disambiguator; for unified test binaries where `lib` and `lib --test` are separate, recompile and splice both units.
  - Define the dirty CGU set as every `.rcgu.o` whose content hash differs from the pristine baseline link's recorded CGU hashes, and splice against the pristine baseline executable.
  - Append only new `RX` code and `R` constants in new `PT_LOAD` segments; resolve any `static`/`thread_local!`/`OnceLock`/`Once` data symbols back to the baseline binary's `RW` definitions (falling back whenever a static's layout or initializer changed); the lifted splicer resolves plain statics this way but refuses thread-local data and references to it, so add TLS relocations (`GOTTPOFF`, `TPOFF32`, `TLSGD`, `TLSLD` and AArch64's equivalents) against the baseline's TLS segment.
  - Resolve x86-64 / AArch64 relocations against `.symtab`, `.dynsym`, `.rela.plt`, `.rela.dyn` (PIE-safe `GOTPCRELX` or non-PIE dev links), extend `.eh_frame_hdr` and DWARF line info, and patch function entries with architecture/distance-aware trampolines (falling back if shorter than required): all in the lifted splicer; extend its relocation set only where rustc's dirty objects need it, and test it against rustc's `.rcgu.o` patches, since rustd only ever fed it Cranelift objects.
  - Record every applied patch object digest into the launch table's `applied_patch_digests` so [test-runner](/quest/m1/vango/test-runner.md) invalidates cached verdicts on every splice.

## Hosts

- linux - ELF64 binary splicing and `bench/build` perf counters require Linux

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m1/vango/graph-and-cache.md) - provides the `vango` DAG scheduler and incremental artifact tracking
- [Single-binary test linking, coalescing, and pre-linked deps in vango](/quest/m1/vango/test-linking.md) - produces the baseline unified test binaries and launch tables

## Related

- [Nightly surgical 1-function overlay splicing in vango](/quest/m2/vango-surgical-overlay.md) - Track B plugging into this ELF splicer
- [Canonical-mount seeded incremental across local worktrees in vango](/quest/m1/vango/seeded-incremental.md) - ensures the edited crate compiles incrementally even on a fresh worktree
- [Relink without rebuilding](/quest/m3/relink.md) - tracks upstream rustc/cargo `.rmeta` early cutoff
- [Waiting: a rustc fork](/quest/m4/fork.md) - records rustc-side cutoff evidence
