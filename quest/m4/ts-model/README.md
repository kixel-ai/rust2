# Translate moq-net's model to TypeScript

## Goal

[rust2-ts](/nightly/ts/README.md) translates the safe build of `moq-net`'s model, including
compressed tracks. Compare its public API with `rust2-wasm` on the same model
cases while preserving native hot-path performance.

## Plan

[Decided 2026-12-11 by the maintainer](https://github.com/kixel-ai/rust2/pull/1625#issuecomment-7645486077)
in `/quest-run`, superseding the December 7 and 10 backend plans.

- ✅ Translate safe Rust. A consumer's own crate whose hot path needs `unsafe`
  gates it behind a Cargo feature, supplies a safe implementation with the feature
  off and tests both builds in native CI. This is [AGENTS.md's](/AGENTS.md)
  exception to the configless rule; `std`, common crates and crates `rust2-wasm`
  serves stay exempt under the [standing policy](/quest/m4/README.md). The
  model path this plan translates is not exempt, though `moq-net` as a whole
  also ships through `rust2-wasm`. Moq owns the log and
  frame storage, forwards `moq-net/fast` to `kio/fast` and compares both paths.
  Rejected built-in TypeScript mappings of private layouts, compiler-supplied
  Rust replacements and wasm32-only twins. [Moq has no wasm32 CI](https://github.com/moq-dev/moq/issues/11103#issuecomment-7505735602).
  [The storage check](/quest/m4/ts-model/log.md) owns the upstream wait and pin.
- ✅ Beyond [standard library and common crate support](/quest/m4/README.md),
  allow bindings only for generic types with web or JS equivalents: stock
  `web-sys`/`js-sys` imports translated from source, or the Rust-native
  [rust2-web](/quest/m4/web-types/README.md) crate. Reject application
  bindings, including substitutes for moq's clock, tasks or storage.
- ✅ Amended 2026-12-13 by the maintainer (comment on [PR #1764](https://github.com/kixel-ai/rust2/pull/1764#issuecomment-7680108030)): supersede the stock `flate2` lowering and npm-package-only approach with a `rust2-web`-style [zlib crate](/quest/m4/zlib/README.md) (`zlib-rs` natively, standalone `zlib-rs` WASM behind `#[wasm_bindgen]` global imports on `wasm32-unknown-unknown`) and switch `moq-net` to it ([moq-dev/moq#11623](https://github.com/moq-dev/moq/issues/11623)). Preserves synchronous flush with zero environment variables or translator config. Reject browser `CompressionStream`, plain `zlib-rs` wrappers, and automatic WASM fallback for unsupported Rust.
- ✅ Keep the independent model pin (`log.md`, waiting on `moq-dev/moq#11389`) and
  [comparison](/quest/m4/ts-model/routes.md) in `m4` alongside the rest of `rust2-ts`.
  Whole `moq-net` ships via `rust2-wasm` first. Amended 2026-12-12 (maintainer):
  `rust2-ts` and [DOM benchmark](/quest/m4/wasm/dom-boundary-bench.md) are deferred to
  `m4` as an additive stretch goal; within `m4`, `dom-boundary-bench` still runs first
  and gates [ts-simplify](/quest/m4/ts-simplify/README.md) and therefore the
  [comparison](/quest/m4/ts-model/routes.md) (superseding the December 11 "neither
  effort gates the other" rule for `routes.md`, while keeping `log.md`'s upstream
  safe-storage pin independent). Moq considers translation only where it measures
  faster or smaller.

**Dependency inventory.** Start from [moq's manifests and source](https://github.com/moq-dev/moq/tree/a2091991cea45431abed0babce86ae81fe0d4070/rs)
with defaults, sessions and fuzzing off. At each pin check Cargo's resolved
features and the actual calls, types and drops reached from the model roots.
A manifest entry alone says nothing about which bodies translate.

| Dependency | Treatment on the model path |
| --- | --- |
| `moq-net`, `kio`, `kixel-net` | Translate safe source, including inline `Path` and the safe log and segment. Gate unsafe implementations and the log's `crossbeam-epoch` dependency behind `fast`. |
| `core`, `alloc`, `std` | Use the runtime's checked operations, including synchronization, time and collections. |
| `bytes`, `hashbrown` (including its hasher), `smallvec`, `arrayvec` | Use [stock safe API mappings](/nightly/ts/src/lower/stock.rs) for byte owners, tables, `SmallVec` and `ArrayString`. The model's `ArrayVec` batches need test, fuzz or async features. |
| `rangemap`, `slab` | Translate range maps and sets from safe source over mapped B-trees. Model slots are now local safe Rust. Only the async priority queue uses `slab` directly. |
| `rand`, `rand_core`, `getrandom`, `tracing` and `tracing-core` | Use stock RNG and subscriber-free tracing semantics. Check reached calls, including enablement and lazy arguments. |
| `serde`, `serde_core`, `thiserror`, `num_enum`, `kio-macros` and derives | Check reached safe code after expansion. Proc macros run on the build host. |
| `url`, `futures`, Tokio, `libc` | Check they stay outside the reached browser model. Session, runtime and native clock dependencies can still appear in a lockfile. |
| `rust2-zlib` / `rust2_web::zlib` (replacing `flate2`, `zlib-rs`) | Native backend runs `zlib-rs`; `wasm32-unknown-unknown` backend calls standalone `zlib-rs` WASM via `#[wasm_bindgen]` global imports ([zlib epic](/quest/m4/zlib/README.md), [moq-dev/moq#11623](https://github.com/moq-dev/moq/issues/11623)). |

Refuse any unsupported operation at its Rust span. For each newly reached
dependency, translate safe code, cover its generic safe API like std with a
Rust differential, or keep the unsafe path behind the upstream feature.
Never exempt a whole crate by name.

## Related

- [rust2-wasm](/quest/m4/wasm/README.md) - browser delivery and crate-split measurements
