# [M] Optimized third-party dependency defaults in vango

## Goal

`vango` builds cached third-party target dependencies at LLVM `opt-level = 2` and workspace crates at `opt-level = 0` by default, always preserving explicit `[profile.*.package.<name>]` overrides, once the build-speed benchmark shows the combined cost falls on both `moq` and `rust2`.

## Plan

- Found by [the profiles-and-abort PR](https://github.com/kixel-ai/rust2/pull/1657), which made `package."*"` overrides skip host units (build scripts, proc macros, and their dependencies keep `build-override`), so a dependency default no longer slows `syn` or a derive crate. Measured on `moq.pro`'s `rs/api` (2026-12-09): heavy one-shot derive crates at `opt-level = 0` cut cold retired instructions by 15.9% (+0.18% warm), while hot expansion engines (`syn`, `quote`, `proc-macro2`, `sqlx-macros`) at `opt-level = 1` save 1.13G instructions per warm rebuild over 363 `sqlx::query*!` calls, breaking even in about 156 warm builds; a consumer keeps those at 1 with a named override.
- `moq`'s `test-run` burns 281.6 CPU-s (774.5G instructions, 43% of warm CI) running 350 unoptimized third-party dependencies, which a cached `opt-level = 2` build would cut. Keep the `panic` strategy and ABI unchanged, and keep explicit per-package levels such as `opt-level = 3` for `rust2-driver`, `rust2-extract`, `rust2-ir`, `loom`, `sonora`, `rubato`, and `zlib-rs`.
- Before enabling any blanket default, record combined `test-build`, `test-edit`, and `test-run` retired instructions and pass counts across `moq`, `rust2` (`rust2-ffi` export and test speed included), and (via [bench-consumer-corpora](/quest/m1/vango/bench-consumer-corpora.md)) `moq.pro` and `rind` in [the build-speed benchmark](/bench/build/README.md) against the stock `dev` baseline, comparing blanket `opt-level = 2` against selective dependency optimization (e.g., `opt-level = 1` vs `2` or targeted overrides, since `moq.pro`'s measurements favored selective optimization).
- Decided 2026-12-09 (maintainer, `/quest-plan`): ✅ no workspace-only Cranelift; keep LLVM on stock profiles rather than introducing backend divergence (rejected: a Cranelift spike; `moq` also rejected `-Z panic-abort-tests` in [moq-dev/moq#11316](https://github.com/moq-dev/moq/issues/11316#issuecomment-7629246162)).

## Hosts

- linux - [the build-speed benchmark](/bench/build/README.md) reads perf counters in a Linux Nix dev shell
