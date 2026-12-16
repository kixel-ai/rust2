# [M] Close vango's remaining cold-build wall-time gap

## Goal

Match Cargo's cold test build wall time on moq and rust2 with stock rustc and matched optimization profiles, preserving cache contents and action key semantics.

## Plan

Keep the [maintainer decisions](https://github.com/kixel-ai/rust2/pull/1810#issuecomment-7687014296). The integration test must wait for the binary digest for cache lookup. Macros and `include_bytes!` can read `CARGO_BIN_EXE_*` during compilation. Keep group membership, isolation and key order unchanged.

Use [alternating cold pairs](/bench/build/README.md#cold-test-builds-at-the-same-optimization-level) at dev opt-level 0 with stock rustc. Compare GNU ld and bundled LLD separately. Retain Cargo HTML, Vango JSON and launch tables under `.tmp/vango-bench/cold-pairs/`. Report normal defaults separately because Vango optimizes dependencies for warm runs.

[Jobserver priority](/bench/build/README.md#jobserver-priority-and-test-group-readiness) cut token waits on the path to aws-lc-sys. The wall gap remains. With bundled LLD on rust2, Cargo finished the binary at 15.04 / 15.13 s and Vango at 15.95 / 16.36 s. The required test compile then took another 1.16 / 1.19 s and the link phase 0.55 / 0.61 s. On moq seven singletons can link early, but the longest GNU link still depends on grouping after the last compile.

Measure the time from the aws-lc-sys script finish through vango-exec and the binary in both tools. Separate rustc child time, artifact processing and metadata release delays on the matched units. On moq check both paths into reqwest (hyper-util and tokio-rustls) before attributing a change to the native build. Target the largest repeatable difference. [Prior measurements](/bench/build/README.md#serial-archives-and-final-links) already cover native archive batching, link hashing and the cost of link inspection.
