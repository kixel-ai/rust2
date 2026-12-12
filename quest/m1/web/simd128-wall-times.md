# [S] Measure +simd128's cold start and wall time on every web engine

## Goal

Measure the published web module with `-Ctarget-feature=+simd128` against the same module without it, at the release builder's `opt-level = "s"`, on Chromium, Firefox, WebKit, Node, Deno, and Bun: cold start (`WebAssembly.compile` and instantiate) and wall time on `bench/ffi`'s cases and `ffi/moq/bench/caller/codec.ts`'s codec path. Record the results in `bench/ffi/simd128.md`, and drop `WEB_RUSTFLAGS` from `ffi/release/package.py` if any engine regresses past its noise.

Non-goals: re-measuring size or instruction counts, which [#1647](https://github.com/kixel-ai/rust2/pull/1647) recorded.

## Plan

- [#1647](https://github.com/kixel-ai/rust2/pull/1647) shipped the flag on size (−1.3% stripped) and V8 instruction counts (flat, −1.1% to −3.9% on the largest payloads), with every engine running the module once. Wall times moved by up to ±40% between rounds on a host at load average 16–26, so they were left out.
- Extend `bench/ffi/simd128.sh` with repeated rounds per engine, run on a quiet host (load average under 2, recorded beside each table), and report medians with their spread so a change beyond the spread is distinguishable from noise.

## Related

- [rust2-wasm](/quest/m2/wasm/README.md) - crate-split benchmark
