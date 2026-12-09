# [M] Zero-syn static FieldDesc reflection JSON codec

## Goal

Ship a zero-`syn`, zero-proc-macro static reflection JSON codec crate—using a declarative item-wrapping `reflect! { ... }` macro (`core::mem::offset_of!` for struct fields and per-variant generated functions for enums, walked by one non-generic JSON serializer/deserializer)—covering the struct, enum, `Option`, `Vec`, map, and serde-attribute shapes used by `moq-auth`, `moq-net::stats`, and `rust2`, verified with differential tests against `serde_json` and measured compile and `swole` runtime benchmarks.

## Plan

- Grounded in the 2026-12-09 25-struct + 5-enum prototype benchmark (retired instructions):
  - `#[derive(Serialize, Deserialize, thiserror::Error)]`: `37.87G` cold / `4.16G` warm (`3.55G` w/ abort).
  - Token-stream expansion cache hit (zero `syn` cold, same generated `serde_derive` code): `17.58G` cold (**-53.6%**) / `4.02G` warm (**-3.4%**; expanding the derives is only a tiny fraction of the warm crate rebuild).
  - Static `FieldDesc` reflection (`v4_reflect`): **`12.91G` cold (-65.9% / 2.9×) / `0.94G` warm (-77.4% / 4.4×; `0.86G` = -79.3% / 4.8× w/ abort)**.
- **Stable-Rust soundness & enum support**: `core::mem::offset_of!` on enum variant fields is unstable (`offset_of_enum`), and `macro_rules!` cannot sit in `#[derive(...)]` position. Use an item-wrapping `reflect! { ... }` macro that emits `offset_of!` `FieldDesc` tables for structs and thin per-variant encode/decode functions for enums; keep partial-initialization writes sound via `MaybeUninit` + drop guards on error (verified under Miri alongside differential tests against `serde_json`).
- Eliminates both proc-macro compilation and cross-crate generic `Serialize`/`Deserialize` visitor re-monomorphization (`serde`/`serde_json` is **46.1%** of `moq-auth`'s LLVM IR). Support `rename`, `rename_all`, `default`, `skip_serializing_if`, `flatten`, and tagged/untagged enums as needed by `moq-auth` and `moq-net::stats`; refuse unsupported shapes at compile time.
- Measure release runtime throughput against `serde_json` via `swole` before adopting on hot paths, and track `moq`'s adoption in `moq-dev/moq#11225`.

## Related

- [Elide proc-macro crate builds via portable expansion cache and WASM macros](/quest/m2/vango/proc-macro-elision.md) - handles third-party crates that still depend on `syn`/`serde_derive`
