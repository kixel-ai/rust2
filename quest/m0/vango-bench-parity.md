# [XS] Fix bench/build/vango.sh test parity checker

## Goal

Make `bench/build/vango.sh`'s parity comparison check process exit statuses, preserve per-target test identities, and fail non-zero whenever `cargo test` and `vango test` differ, crash, or produce zero tests, so `vango` parity results are trustworthy before cutover.

Non-goals: adding new benchmark corpora (owned by [bench-consumer-corpora](/quest/m1/vango/bench-consumer-corpora.md)) or rewriting `bench/build` into Rust/`xtask` (owned by [bench-consolidate](/quest/m3/bench-consolidate.md)).

## Plan

Today `bench/build/vango.sh:51-54` strips target headers (`Running ...`) and sorts bare test names from `libtest` output, while lines 104-107 ignore both commands' exit codes with `|| true`. That reports false parity when both runs crash empty or when two same-named tests in different targets swap pass/fail outcomes.

- Capture exit codes of `cargo test` and `vango test` explicitly instead of swallowing them with `|| true`, and fail the script when exit statuses diverge or either run records zero tests.
- Align `vango test`'s `Running ...` header format with Cargo's or parse both logs onto a shared `(workspace_relative_src_path, target_kind, test_name, outcome)` key (accounting for `harness.rs:58`'s absolute paths and unified test binaries from `link.rs:427` where multiple targets share one executable).
- Fail `vango.sh` with a non-zero exit code when `parity.diff` is non-empty instead of only printing a message.
- Verify with a regression check (or shell unit test) that two empty logs, a non-zero process crash, and swapped outcomes between same-named tests in different targets all fail parity loudly.

## Related

- [Stop vango-shim test-binary restores from hitting ETXTBSY](/quest/m0/vango-cache/shim-test-etxtbsy.md) - exercises `bench/build/vango.sh` parity verification
- [vango: Cargo replacement over stock rustc](/quest/m1/vango/README.md) - uses `vango.sh` parity checks before replacing Cargo
- [Add rind and local moq.pro corpora to vango build benchmarks](/quest/m1/vango/bench-consumer-corpora.md) - runs additional consumer suites through this parity check
