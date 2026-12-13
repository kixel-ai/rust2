# m2: research and post-v1

## Goal

Research with a named consumer and non-blocking post-v1 improvements:
- [ffi-ergonomics](/quest/m2/ffi-ergonomics/README.md) (per-language scoped-borrow, iterator, error, and TypeScript sugar split out of `m1/ffi-native-surfaces`), [ffi-dev-skip-leaf-mir](/quest/m2/ffi-dev-skip-leaf-mir.md), and non-ABI FFI follow-ups ([ts-disposable-lint](/quest/m2/ts-disposable-lint.md), `ffi-callback-borrowed-object`, `frame-delivery`, and waiting `private-field-value` on draft PR `#1133`).
- [mir-cancel-safety](/quest/m2/mir-cancel-safety.md) (native `rustc_driver` MIR `Poll::Pending` + `Yield` instrumentation for exhaustive cancellation testing on `moq` and `moq.pro`), [rust-pure-resource-effects](/quest/m2/rust-pure-resource-effects.md) (`--deny-alloc` / `--deny-lock` hot-path checks over `rust-pure`), and [rust-wire-ts-client](/quest/m2/rust-wire-ts-client.md) (direct TypeScript types and typed `fetch` client over `rust-wire`'s IR).
- [mir-vm](/quest/m2/mir-vm/README.md) Stage 1 + deterministic `kio`/`tokio::sync` async shims ([async-shims](/quest/m2/mir-vm/async-shims.md)), remaining `vango` follow-ups (`vango-wasm-proc-macros`, `vango-tailscale-seeds`, [vango-share-exec](/quest/m2/vango-share-exec.md)), [lite-mono-bloat](/quest/m2/lite-mono-bloat.md), and [nix-release-gap-rest](/quest/m2/nix-release-gap-rest.md).
- Shared release plumbing: [release-multi-workspace](/quest/m2/release-multi-workspace.md) and [release-api-diff](/quest/m2/release-api-diff.md).

## Plan

- Measure before building or committing to new ABI/compiler machinery: each spike records its evidence in `bench/ffi/` or `bench/build/` and rescopes or drops follow-up work.
- `rust2-ts` (along with `dom-boundary-bench`, `ts-simplify`, and `ts-release`) lives in [m4](/quest/m4/README.md) as an additive stretch goal behind shipping `moq` with `rust2-wasm` first; [release-multi-workspace](/quest/m2/release-multi-workspace.md) runs independently for `rust2-std` and `rust2-release`.
