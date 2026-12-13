# [XS] Fix bench/build/vango.sh test parity checker

## Goal

Make `bench/build/vango.sh`'s parity comparison check process exit statuses, preserve per-target test identities, and fail non-zero whenever `cargo test` and `vango test` differ, crash, or produce zero tests, so `vango` parity results are trustworthy before cutover.

Non-goals: adding new benchmark corpora (owned by [bench-consumer-corpora](/quest/m1/vango/bench-consumer-corpora.md)) or rewriting `bench/build` into Rust/`xtask` (owned by [bench-consolidate](/quest/m3/bench-consolidate.md)).

## Plan

Today `bench/build/vango.sh:51-54` strips target headers (`Running ...`) and sorts bare test names from `libtest` output, while lines 104-107 ignore both commands' exit codes with `|| true`. That reports false parity when both runs crash empty or when two same-named tests in different targets swap pass/fail outcomes.

- Capture exit codes of `cargo test` and `vango test` explicitly instead of swallowing them with `|| true`, and fail the script when exit statuses diverge or either run records zero tests.
- Parse target headers alongside test lines in `outcomes()` so each record is keyed by `(target_identity, test_name, outcome)` (normalizing paths/hashes that differ between `cargo-target` and `target/vango` while preserving package and target kind/name).
- Fail `vango.sh` with a non-zero exit code when `parity.diff` is non-empty instead of only printing a message.
- Verify with a regression check (or shell unit test) that two empty logs, a non-zero process crash, and swapped outcomes between same-named tests in different targets all fail parity loudly.

## Related

- [Benchmark vango-cache parity against mbx 2.0 and file fleet cutover issues](/quest/m0/vango-cache/parity-and-cutover.md) - relies on trustworthy parity checks ahead of cutover
- [Add rind and local moq.pro corpora to vango build benchmarks](/quest/m1/vango/bench-consumer-corpora.md) - runs additional consumer suites through this parity check
