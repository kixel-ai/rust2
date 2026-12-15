# [S] Eliminate duplicate opt-level=1 unit splits and trace moq-pro no-op misses

## Goal

Keep `vango`'s built-in `opt-level = 1` default for third-party target dependencies under dev profiles while eliminating the duplicate host/target opt-level unit split (which expanded `moq` from 558 to 853 actions and compiled crates like `object_store` twice with identical features) and fixing the unexplained `moq-pro` no-op rebuild miss (`49 of 599` actions re-run on an unchanged tree).

Non-goals: reverting `vango`'s built-in `opt-level = 1` default for third-party dev dependencies back to `0`.

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` Vango audit): ✅ keep `opt-level = 1` as `vango`'s built-in default for third-party dev target dependencies and fix the duplicate action split (`558 -> 853` actions on `moq`) (rejected: reverting default to `opt-level = 0`; leaving the duplicate unit split unfixed).

- **Audit and collapse duplicate unit splits (`vango/src/profile.rs`, `unit.rs`):**
  - Inspect why `moq` jumps from `558` to `853` actions under default `dev` (`bench/build/README.md:561`), including crates compiled twice with identical features at different opt levels (`object_store`) and build scripts (`libsqlite3-sys`) receiving `OPT_LEVEL=1` (16.3 s).
  - Share identical host/target units where valid and avoid unnecessary double-compilation of third-party crates across dev profile overrides.
- **Root-cause `moq-pro` no-op rebuild misses:**
  - Reproduce the `49 of 599` actions re-run on the first unchanged `moq-pro` rebuild (`bench/build/README.md:572, 580`) using `vango explain --last --json`, fix the unstable key/stamp/input cause, and add a regression test.
- **Measure before and after:** run `bench/build/vango.sh moq rust2` (and `moq-pro` locally where available) and record before/after action counts, cold `test-build` instructions, and zero-rerun no-op counts in [bench/build/README.md](/bench/build/README.md).
