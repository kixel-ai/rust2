# [M] Zero-syn static FieldDesc reflection JSON codec

## Goal

Ship a zero-`syn`, zero-proc-macro static reflection JSON codec crate—using declarative `macro_rules!` and `core::mem::offset_of!` to emit `&'static [FieldDesc]` schema tables walked by one non-generic JSON serializer/deserializer—covering the struct, enum, `Option`, `Vec`, map, and serde-attribute shapes used by `moq-auth`, `moq-net::stats`, and `rust2`, verified with differential tests against `serde_json` and measured retired-instruction benchmarks.

## Plan

- Grounded in the 2026-12-09 25-struct + 5-enum prototype benchmark (retired instructions):
  - `#[derive(Serialize, Deserialize, thiserror::Error)]`: `37.87G` cold / `4.16G` warm (`3.55G` w/ abort).
  - Token-stream expansion cache hit (zero `syn` cold, same generated `serde_derive` code): `17.58G` cold (**-53.6%**) / `4.02G` warm (**-3.4%** — 96.6% of warm cost is compiling the ~23 KB/struct of generic `serde_derive` code!).
  - Static `FieldDesc` reflection (`v4_reflect`): **`12.91G` cold (-65.9% / 2.9×) / `0.94G` warm (-77.4% / 4.4×; `0.86G` = -79.3% / 4.8× w/ abort)**.
- Eliminates both proc-macro compilation and cross-crate generic `Serialize`/`Deserialize` visitor re-monomorphization (`serde`/`serde_json` is **46.1%** of `moq-auth`'s entire LLVM IR).
- Support `rename`, `rename_all`, `default`, `skip_serializing_if`, `flatten`, and tagged/untagged enums as needed by `moq-auth` and `moq-net::stats`; refuse unsupported field shapes at compile time rather than falling back silently.
- Prove byte-for-byte JSON parity (and identical error cases) against `serde_json` via differential tests, and measure runtime throughput via `swole`. Tracks `moq`'s adoption in `moq-dev/moq#11225`.

## Related

- [Elide proc-macro crate builds via portable expansion cache and WASM macros](/quest/m2/vango/proc-macro-elision.md) - handles third-party crates that still depend on `syn`/`serde_derive`
