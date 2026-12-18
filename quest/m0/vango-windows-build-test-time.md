# [S] Cut Windows Vango build integration test time below 30s

## Goal

Profile the four slow Windows MSVC build integration tests in `vango/crates/vango/tests/build.rs` (`a_matching_driver_compiles_unit_tests_over_the_lib`, `cross_compiles_target_units_only`, `test_targets_share_integration`, `tests_run_like_cargo`) and reduce their runtime safely below nextest's 30-second slow threshold without losing real compiler coverage or raising deadlines.

Non-goals: raising `.config/nextest.toml` deadlines, sharing mutable action stores or workspaces across tests, or duplicating Linux-only nested build timing work (`#1871`/`#1969`).

## Plan

During [PR #1986](https://github.com/kixel-ai/rust2/pull/1986) on Windows x64 MSVC (`mise exec -- quest gate just ci`), nextest flagged four cases in `vango/crates/vango/tests/build.rs` as slow: `a_matching_driver_compiles_unit_tests_over_the_lib` (54.7s), `cross_compiles_target_units_only` (40.3s), `test_targets_share_integration` (41.9s), and `tests_run_like_cargo` (45.6s). This lane is distinct from [PR #1986](https://github.com/kixel-ai/rust2/pull/1986)'s shim-suite MSVC seed and from Linux-only nested build time work.

- **Profile from the landed baseline:** starting from [PR #1985](https://github.com/kixel-ai/rust2/pull/1985)'s landed `vango-windows` nextest group (`max-threads = 2` in `.config/nextest.toml`) and shared-binary fixture split, measure each of the four cases on Windows x64 MSVC both alone and under the full Vango nextest schedule, breaking out:
  1. Compiler and MSVC SDK discovery.
  2. Fixture and cache setup.
  3. Nested build and link time.
  4. Test executable launch time.
- **Fix measured bottlenecks:** remove duplicated setup or share only measured immutable prerequisites (never mutable action stores or workspaces), preserving real compiler coverage, cross-target unit selection, launch-table assertions, and existing nextest deadlines.
- **Verify:** report paired before/after per-case and full-suite timings on the same Windows x64 MSVC host (`mise exec -- quest gate just vango test`), confirming all four cases stay safely below nextest's 30s slow threshold without worsening suite contention.

## Hosts

- windows - reproduce, profile, and verify on Windows x64 MSVC

## Closes

- [#2015](https://github.com/kixel-ai/rust2/issues/2015)
