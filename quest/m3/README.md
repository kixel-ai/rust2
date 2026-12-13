# m3: deferred

## Goal

Work that waits on upstream, `moq`, a release cut, or evidence, plus deferred internal tooling and low-priority follow-ups: [repo-restructure](/quest/m3/repo-restructure/README.md) (`rust2-pack`, `rust-surfaces`, remaining `xtask/` slices, `nix-and-mise`), [bench-consolidate](/quest/m3/bench-consolidate.md), deferred `vango` / `mir-vm` binary-rewriting, `sancov`, overlay, warm-worker, mono-bank, and daemon tracks ([vango-elf-splicing](/quest/m3/vango-elf-splicing.md), [vango-surgical-overlay](/quest/m3/vango-surgical-overlay.md), [vango-dedup-lib-test](/quest/m3/vango-dedup-lib-test.md), [vango-overlay-expansion-only](/quest/m3/vango-overlay-expansion-only.md), [vango-affected-tests](/quest/m3/vango-affected-tests.md), [vango-warm-workers](/quest/m3/vango-warm-workers.md), [vango-mono-bank](/quest/m3/vango-mono-bank.md), [mir-vm-persistent-frontend](/quest/m3/mir-vm-persistent-frontend.md)), upstream build-speed levers ([relink](/quest/m3/relink.md), [TPDE](/quest/m3/tpde.md), [generation-time](/quest/m3/generation-time.md)), upstream waits (`nightly-batch`, `ffi-shipping-facade`, `session-quic`, `swift-async-reader`, `swift-bytes-span`, `vango-macos-warm-host`), recurring watches ([semver-checks-watch](/quest/m3/semver-checks-watch.md), [ts-ecosystem-watch](/quest/m3/ts-ecosystem-watch.md)), and the ABI 2 release-cut gate ([verify-first-release-cut](/quest/m3/verify-first-release-cut.md)).

## Plan

Binding targets not planned without a paying consumer: C# / Unity, Dart / Flutter, React Native, Java without Kotlin (JNI serves it and Android lacks FFM), Ruby, PHP, Elixir, Lua, game engines, and WASI Component Model (dropped in [PR #967](https://github.com/kixel-ai/rust2/pull/967); WASI hosts load the C ABI as a `wasm32-wasip1` core module).
