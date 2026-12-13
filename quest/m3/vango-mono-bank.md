# [M] Spike workspace-wide generic monomorphization bank in vango

## Goal

Benchmark workspace-wide generic monomorphization sharing (`-Z share-generics=yes`, upstream `-Z cross-crate-inline-threshold` / thin-LTO-free sharing, and an optional shared mono-bank crate strategy) in `vango` on `moq` and `rust2`, measuring retired instructions, build CPU, and cache hit rates in [bench/build](/bench/build/README.md) before deciding whether to ship production support in `vango`.

Non-goals: forking `rustc` (tracked in [the fork ledger](/quest/m4/fork.md)), shipping unmeasured mono-bank machinery into `m1`'s stock-`rustc` `vango` core, or duplicating `rust2-lite`'s source-level `generic_boundary` lint.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`): ✅ defer a `vango` workspace mono-bank / `-Z share-generics=yes` spike to `m3` so it builds on `m1` `vango`'s settled baseline and [lite-mono-bloat](/quest/m2/lite-mono-bloat.md)'s real hotspot measurements.

Implementation (measurement-first spike):
- Use [lite-mono-bloat](/quest/m2/lite-mono-bloat.md) to identify how much of `moq`'s and `rust2`'s remaining compile CPU comes from duplicate monomorphizations of shared dependency generics (`tokio`, `serde`, `bytes`, `axum`, `sqlx`) across workspace crates and test binaries.
- Benchmark in [bench/build](/bench/build/README.md) on `moq` (`build`, `test-build`, `test-edit`, `edit-leaf`, `edit-hub`):
  1. Stock `rustc` baseline (`vango` default).
  2. Nightly `-Z share-generics=yes` across workspace + dependency crates (verifying cacheability and incremental invalidation impact in `vango-cache`).
  3. Prototype shared mono-bank crate pre-instantiating hot dependency generics once per workspace graph, measuring net cold vs warm retired instructions and cache invalidation blast radius.
- Record results in [bench/build/README.md](/bench/build/README.md) and either follow up with a scoped `vango` implementation quest or close the idea with evidence.

## Hosts

- linux - [the build-speed benchmark](/bench/build/README.md) runs in a Linux Nix dev shell that reads perf counters

## Related

- [Add --profile monomorphization bloat report to rust2-lite](/quest/m2/lite-mono-bloat.md) - measures which generic instantiations actually dominate workspace compile CPU
- [vango: Cargo replacement over stock rustc](/quest/m1/vango/README.md) - `m1` baseline this spike compares against
