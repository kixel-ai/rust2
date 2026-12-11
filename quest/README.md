# rust2 questline

## Goal

Keep the repository's living work organized as visible, versioned quests, grouped into milestones ordered by priority.

## Plan

- **m0** holds urgent fixes, red nightlies, and immediate velocity wins paid on every run (caching including [vango-cache](/quest/m0/vango-cache/README.md) replacing `mbx`/`mbx-cache`, test/CI CPU, toolchain bumps).
- **m1** holds work with a consumer waiting on it now:
  - [repo-restructure](/quest/m1/repo-restructure/README.md) (stable-root workspace flip + `nightly/` isolation, shared `step/` harness, `ffi/pack` + `oxc` + Rust surfaces, `xtask/`, and modular `nix/` + generated `mise.windows.toml`),
  - [rust2-ffi](/ffi/README.md) (`ffi-split`, `ffi-refs`, `ffi-native-surfaces`, `ffi-rs`, and v1 fixes) for `moq`'s binding switch and `kixel-ai/code`,
  - [web](/quest/m1/web/README.md) (`unload()`, `+simd128`, `kio-timers`, `@rust2/std` Web Platform ergonomics, and Web Streams),
  - [ts-simplify](/quest/m1/ts-simplify/README.md) (pure safe-Rust DOM/orchestration translator sharing `@rust2/std` ABI 2 alongside `rust2-wasm`),
  - [rust2-release](/release/README.md) (fast Rust workspace releaser replacing `release-plz`), and
  - [vango](/quest/m1/vango/README.md) (stock-`rustc` Cargo replacement and fleet-CPU build/test orchestrator).
- **m2** holds research and non-blocking post-v1 work with a named consumer: [rust2-wasm](/quest/m2/wasm/README.md) (crate-split `dom-boundary-bench`), [ts-wasm-bindgen](/quest/m2/ts-wasm-bindgen.md), [prebuilt `rust2-ts` releases](/quest/m2/ts-release/README.md) + shared driver/release infrastructure, [bench-consolidate](/quest/m2/bench-consolidate.md), [rust-lite](/quest/m2/rust-lite/README.md), [mir-vm](/quest/m2/mir-vm/README.md), nightly/speculative `vango-*` research tracks, and non-ABI FFI follow-ups.
- **m3** holds deferred work waiting on upstream, `moq`, or evidence: upstream build-speed levers ([relink](/quest/m3/relink.md), [TPDE](/quest/m3/tpde.md), [generation-time](/quest/m3/generation-time.md)), low-priority `rust2-ts` follow-ups (`ts-model`, `ts-configless`, `ts-fuzz`, `ts-rustlantis`, `ts-tsrs`), parked/upstream waits, recurring ecosystem watches, and [verify-first-release-cut](/quest/m3/verify-first-release-cut.md).
- **m4** holds long-term research ([the rustc fork ledger](/quest/m4/fork.md)).

Charter and standing rules:
- `rust2` holds new Rust projects until each earns its own repository, as [kixel-ai/crabx](https://github.com/kixel-ai/crabx) and [kixel-ai/swole](https://github.com/kixel-ai/swole) did (`kla`, `rust2-release`, and `vango` live here alongside `rust2-ffi` and `rust2-ts`; `rust2-lean` and `rust2-pub` remain in the workspace until [delete-lean-and-pub](/quest/m0/delete-lean-and-pub.md) removes them).
- One Rust codebase callable from any language or framework, with no manual wrappers or annotations. Safety, exact semantics, and avoiding refusals rank first, performance second, ergonomics third.
- In browsers, `rust2-wasm` is `moq`'s route for compute/`unsafe` crates and `rust2-ts` is the separate binary for pure safe-Rust DOM/Web-API orchestration, sharing `@rust2/std` at crate boundaries.
- Fleet build/test CPU is a first-class engineering priority (`vango`, `rust-lite`, `mir-vm`, and the 100x performance workflows targeting [generation time](/quest/m3/generation-time.md), [frame delivery](/quest/m2/frame-delivery.md), and edit-to-test-verdict CPU): ship worthwhile measured gains incrementally, prototype across compiler/cache/API boundaries when measurements justify it, and keep a compiler fork gated on [the fork ledger](/quest/m4/fork.md).
