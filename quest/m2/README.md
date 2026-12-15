# m2: research and post-v1

## Goal

Research with a named consumer and non-blocking post-v1 improvements:
- [ffi-ergonomics](/quest/m2/ffi-ergonomics/README.md) (per-language scoped-borrow, iterator, error, and TypeScript sugar split out of `m1/ffi-native-surfaces`), and non-ABI FFI follow-ups ([ts-disposable-lint](/quest/m2/ts-disposable-lint.md), `ffi-callback-borrowed-object`, `frame-delivery`, and waiting `private-field-value` on draft PR `#1133`).
- [rust-pure-resource-effects](/quest/m2/rust-pure-resource-effects.md) (`--deny-alloc` / `--deny-lock` hot-path checks over `rust-pure`), and [rust-wire-ts-client](/quest/m2/rust-wire-ts-client.md) (direct TypeScript types and typed `fetch` client over `rust-wire`'s IR).
- [vango-surgical-overlay-bloat](/quest/m2/vango-surgical-overlay-bloat.md) (profiling and cutting splice latency/bloat plus `moq-net --features async` edit baseline), [vango-ecosystem](/quest/m2/vango-ecosystem/README.md) (Cargo compatibility, CLI/fetch, Hub TLS, `nextest` ergonomics, and pinned `tokio`/`quinn` benchmarks), and [mir-vm](/quest/m2/mir-vm/README.md) Stage 1 + gated `kio`/`tokio::sync` async shims ([async-shims](/quest/m2/mir-vm/async-shims.md)).

## Plan

- Measure before building or committing to new ABI/compiler machinery: each spike records its evidence in `bench/ffi/` or `bench/build/` and rescopes or drops follow-up work.
- `rust2-ts` (along with `ts-simplify` and `ts-release`) lives in [m4](/quest/m4/README.md) as an additive stretch goal behind shipping `moq` with `rust2-wasm` first.
