# [M] Run proc macros as WASM in vango once rustc supports it

## Goal

`vango` builds each proc macro once as a WASM module that every host triple loads, through rustc's `-Z wasm-proc-macros` ([rust-lang/rust#160389](https://github.com/rust-lang/rust/issues/160389)), so a proc macro and the `syn`/`quote`/`proc-macro2` subtree under it compile once for the whole fleet instead of once per triple, keyed and restored by the existing action cache.

## Plan

[The proc-macro subtree measurement](/bench/build/README.md#proc-macro-subtree) puts the cost this removes at up to about 710 CPU-s every six months across three triples for moq-relay alone, so the work is worth doing only once upstream does the hard part. Split from [vango-proc-macro-elision](/quest/m2/vango-proc-macro-elision.md) on 2026-12-12 by the maintainer's decision. The maintainer kept it on 2026-12-12, overriding the reviewers who recommended dropping it, alongside the expansion cache that quest now builds.

- Upstream merged the unstable flag and partial plumbing ([rust-lang/rust#160854](https://github.com/rust-lang/rust/pull/160854), [#160981](https://github.com/rust-lang/rust/pull/160981)); the working implementation, [rust-lang/rust#157590](https://github.com/rust-lang/rust/pull/157590) for `wasm32-wasip2`, is an open draft.
- Build proc-macro units for the WASM target and the rest for the host, as cross-compiling does, and key the WASM units on no host property, so every triple restores the same result.
- Check moq-relay's macros load: usage-derive is the one to try first, since Blaze's own WASM proc macros (not rustc's) failed it with Wasmtime's "too many locals" ([bench/build](/bench/build/README.md#edit-to-run)).
- Measure it on `bench/build/proc-macros.sh`: per-triple compile cost of the subtree before and after, and expansion time in each consumer.

## Waiting

- rust-lang/rust: `-Z wasm-proc-macros` builds and loads proc macros on nightly without a patched toolchain (the implementation in [rust-lang/rust#157590](https://github.com/rust-lang/rust/pull/157590) or its successor merged, tracked by [rust-lang/rust#160389](https://github.com/rust-lang/rust/issues/160389)); check that the tracking issue's "Implement the MCP" step is done and a nightly builds `serde_derive` as WASM and expands with it.

## Required

- [Cross-compiling with --target in vango](/quest/m1/vango/cross-targets.md) - host and target units with their own triples, which WASM proc-macro units build on
