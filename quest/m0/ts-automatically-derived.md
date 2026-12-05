# [S] Trust only built-in derives in the TS driver

## Goal

The TS driver treats an impl as a derive only when `builtin_derived` proves it is core's built-in derive. Today it also accepts a bare `#[automatically_derived]`, which a procedural macro (`derivative`, `educe`) or a hand-written impl may carry over custom `Clone` or `PartialEq` logic. Fixing this keeps such a crate from being silently miscompiled.

Non-goals: changing what the driver does for genuine built-in derives.

## Plan

Evidence: `ts/src/lower/library.rs:834`'s `clone_only_copies`, from [kixel-ai/rust2#23](https://github.com/kixel-ai/rust2/pull/23), treats a `Clone` carrying `#[automatically_derived]` as copying its fields alone. A translated `Clone` that counts or changes state is then skipped, so the output differs from native Rust. [kixel-ai/rust2#1370](https://github.com/kixel-ai/rust2/pull/1370) fixes the same bug in `ffi`, which the maintainer ruled an `m0` correctness blocker.

- The raw check also appears at:
  - `ts/src/lower/library.rs:971`
  - `ts/src/lower/collections.rs:1261` and `:1742`
  - `ts/src/lower/mod.rs:166`
  - `ts/src/lower/bindgen/mod.rs:239` and `:258`
  - `ts/src/lower/mir/decided.rs:609`
- Audit each site: switch it to a built-in-derive check where trusting the attribute changes semantics, and leave a one-line reason where it doesn't.
- `driver/lean/src/lower.rs:2477`'s `builtin_derived` and `ffi/src/collect.rs`'s are near-duplicates. Reuse one through the drivers' shared front end (`driver/`) if it fits.
- Add a differential fixture case: an `#[automatically_derived]` `Clone` with observable behavior, and a `PartialEq` that ignores a field, each run against native Rust.

## Related

- [ffi variant](/quest/m0/ffi-automatically-derived.md) - the same fix in `ffi` ([kixel-ai/rust2#1370](https://github.com/kixel-ai/rust2/pull/1370))
