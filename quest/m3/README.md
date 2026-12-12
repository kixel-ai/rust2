# m3: deferred

## Goal

Work that waits on upstream, `moq`, a release cut, or evidence, plus low-priority follow-ups: upstream build-speed levers ([relink](/quest/m3/relink.md), [TPDE](/quest/m3/tpde.md), [generation-time](/quest/m3/generation-time.md)), low-priority `rust2-ts` follow-ups ([ts-model](/quest/m3/ts-model/README.md), [ts-configless](/quest/m3/ts-configless.md), [ts-tsrs](/quest/m3/ts-tsrs.md), [ts-slice-try-into-array](/quest/m3/ts-slice-try-into-array.md), [web-types](/quest/m3/web-types/README.md)), upstream waits (`nightly-batch`, `ffi-shipping-facade`, `session-quic`, `swift-async-reader`, `swift-bytes-span`, `ts-fma-allowance`, `vango-macos-warm-host`, `android-35-16k-image-report`), recurring watches ([semver-checks-watch](/quest/m3/semver-checks-watch.md), [ts-ecosystem-watch](/quest/m3/ts-ecosystem-watch.md)), and the ABI 2 release-cut gate ([verify-first-release-cut](/quest/m3/verify-first-release-cut.md)).

## Plan

Standing `rust2-ts` unsafe policy (decided 2026-11-07, updated 2026-12-04):
1. ✅ Safe Rust is the contract, and where translation effort goes. A consumer's own crate with an `unsafe` hot path gates it behind a Cargo feature with a native-tested safe implementation ([AGENTS.md](/AGENTS.md)); items 2 and 4 are the exemptions.
2. ✅ `unsafe` inside `std` and common crates is wrapped at their safe API (`std`, `hashbrown`, `bytes`, [tokio's channels](/nightly/ts/src/lower/tokio.rs), [smallvec](/nightly/ts/src/lower/smallvec.rs)) rather than translated.
3. ✅ Rust-to-TypeScript translation refuses raw-pointer dereferences and arithmetic, unions, and explicit `std::alloc` operations at the source span. Raw-pointer equality requires both operands to be made in the comparing body from live references, `Arc::as_ptr`, `Rc::as_ptr`, `Weak::as_ptr`, or null.
4. ✅ An `unsafe`-heavy or compute crate a browser consumer needs compiles to WASM behind its public API through `rust2-wasm`, interoperating with `rust2-ts` crates over `@rust2/std`.

Binding targets not planned without a paying consumer: C# / Unity, Dart / Flutter, React Native, Java without Kotlin (JNI serves it and Android lacks FFM), Ruby, PHP, Elixir, Lua, game engines, and WASI Component Model (dropped in [PR #967](https://github.com/kixel-ai/rust2/pull/967); WASI hosts load the C ABI as a `wasm32-wasip1` core module).
