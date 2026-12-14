# rust2 questline

## Goal

Keep the repository's living work organized as visible, versioned quests, grouped into milestones ordered by priority.

## Plan

- **m0** holds urgent fixes, red nightlies, and immediate velocity wins paid on every run (caching and per-build telemetry including [vango-cache](/quest/m0/vango-cache/README.md) replacing `mbx`/`mbx-cache`, `vango` benchmark parity, CI dispatch decoupling, test/CI CPU, toolchain bumps).
- **m1** holds work with a consumer waiting on it now:
  - [rust2-ffi](/ffi/README.md) (`ffi-split`, `ffi-refs`, `ffi-native-surfaces` core `std_ref` migration, `ffi-rs`, `ffi-release-lto-time`, and v1 fixes) for `moq`'s binding switch (including `rust2-wasm`) and `kixel-ai/code`,
  - [rust-pure](/quest/m1/rust-pure/README.md) (MIR pure-crate and `--deny-panic` verification for `moq`, `moq.pro`, and `rind` parsers and pure cores),
  - [rust-wire](/quest/m1/rust-wire/README.md) (zero-config `serde` + directional `wire.json` lock first, then `axum` -> OpenAPI 3.1 once `moq.pro` decouples runtime RBAC/audit policy),
  - [web](/quest/m1/web/README.md) (`unload()`, `+simd128`, `@rust2/std` Web Platform ergonomics, and Web Streams) for shipping `moq` in browsers via `rust2-wasm`,
  - [rust2-release](/release/README.md) (fast Rust workspace releaser replacing `release-plz`), and
  - [vango](/quest/m1/vango/README.md) (stock-`rustc` Cargo replacement, custom profiles, miss/critical-path explanation, consumer benchmarks, and fleet-CPU build/test orchestrator with foreign-action CAS).
- **m2** holds research and non-blocking post-v1 work with a named consumer: [ffi-ergonomics](/quest/m2/ffi-ergonomics/README.md) (per-language scoped/iterator/error ergonomics split out of `m1`), [rust-pure-resource-effects](/quest/m2/rust-pure-resource-effects.md) (`--deny-alloc` / `--deny-lock` hot-path checks), [rust-wire-ts-client](/quest/m2/rust-wire-ts-client.md), shared compiler/release infrastructure ([lite-mono-bloat](/quest/m2/lite-mono-bloat.md), [ffi-dev-skip-leaf-mir](/quest/m2/ffi-dev-skip-leaf-mir.md)), [mir-vm](/quest/m2/mir-vm/README.md) Stage 1 + `kio`/`tokio::sync` async shims, [ts-disposable-lint](/quest/m2/ts-disposable-lint.md), and non-ABI FFI follow-ups.
- **m3** holds deferred work waiting on upstream, `moq`, or evidence: [repo-restructure](/quest/m3/repo-restructure/README.md) (`ffi/pack` + `oxc` + Rust surfaces, remaining `xtask/` slices, and modular `nix/` + generated `mise.windows.toml`), [bench-consolidate](/quest/m3/bench-consolidate.md), heavy binary-rewriting / instrumentation / daemon / warm-worker tracks ([vango-splice-repeat](/quest/m3/vango-splice-repeat.md), [vango-surgical-overlay](/quest/m3/vango-surgical-overlay.md), [vango-affected-tests](/quest/m3/vango-affected-tests.md), [vango-warm-workers](/quest/m3/vango-warm-workers.md), [vango-lint](/quest/m3/vango-lint.md), [mir-vm-persistent-frontend](/quest/m3/mir-vm-persistent-frontend.md)), upstream build-speed levers ([relink](/quest/m3/relink.md), [TPDE](/quest/m3/tpde.md), [generation-time](/quest/m3/generation-time.md)), upstream waits, recurring ecosystem watches, and [verify-first-release-cut](/quest/m3/verify-first-release-cut.md).
- **m4** holds long-term research and additive stretch goals: [rust2-ts](/nightly/ts/README.md) and the work it requires ([dom-boundary-bench](/quest/m4/wasm/dom-boundary-bench.md), [ts-simplify](/quest/m4/ts-simplify/README.md), [ts-release](/quest/m4/ts-release/README.md), [ts-model](/quest/m4/ts-model/README.md), [web-types](/quest/m4/web-types/README.md), [zlib](/quest/m4/zlib/README.md), [ts-configless](/quest/m4/ts-configless.md), [ts-tsrs](/quest/m4/ts-tsrs.md), and `rust2-ts` follow-ups) behind shipping `moq` with `rust2-wasm` first, plus [the rustc fork ledger](/quest/m4/fork.md).

Charter and standing rules:
- `rust2` holds new Rust projects until each earns its own repository, as [kixel-ai/crabx](https://github.com/kixel-ai/crabx), [kixel-ai/swole](https://github.com/kixel-ai/swole), and [kixel-ai/kla](https://github.com/kixel-ai/kla) did (`rust2-release`, `rust2-lite`, and `vango` live here alongside `rust2-ffi` and `rust2-ts`).
- One Rust codebase callable from any language or framework, with no manual wrappers or annotations. Safety, exact semantics, and avoiding refusals rank first, performance second, ergonomics third.
- In browsers, `moq` ships on `rust2-wasm` first; `rust2-ts` is an additive stretch goal in `m4` for pure safe-Rust DOM/Web-API orchestration, sharing `@rust2/std` at crate boundaries.
- Fleet build/test CPU is a first-class engineering priority (`vango`, `rust-lite`, `mir-vm`, and the 100x performance workflows targeting [generation time](/quest/m3/generation-time.md), [frame delivery](/quest/m2/frame-delivery.md), and edit-to-test-verdict CPU): ship worthwhile measured gains incrementally, prototype across compiler/cache/API boundaries when measurements justify it, and keep a compiler fork gated on [the fork ledger](/quest/m4/fork.md).
