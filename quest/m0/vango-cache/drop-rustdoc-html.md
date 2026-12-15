# [XS] Remove hardcoded rustdoc 1.98.1 HTML caching from vango-shim

## Goal

Delete the hardcoded `rustdoc 1.98.1` HTML output caching and search-index JSON patching (`vango-shim/src/rustdoc/html.rs`) so `vango-shim` stays slim, stops passing `RUSTC_BOOTSTRAP=1 -Zunstable-options`, and carries no version-pinned dead code across Rust upgrades, while keeping `rustdoc --output-format=json` caching used by `rust2-release`.

Non-goals: removing `rustdoc --output-format=json` caching or adding version-agnostic HTML doc caching.

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` Vango audit): ✅ delete `rustdoc` HTML caching in `vango-shim` and keep JSON caching (rejected: investing in version-agnostic HTML caching; leaving dead `1.98.1`-pinned code in place).

- Remove `vango-shim/src/rustdoc/html.rs` (and its tests/dispatch branches in `rustdoc.rs` and `compile.rs`), letting non-JSON `rustdoc` HTML invocations pass through uncached.
- Preserve `rustdoc --output-format=json` caching intact and keep its regression tests passing.
- Update [vango/README.md](/vango/README.md) to document that `vango-shim` caches `rustdoc` JSON and passes HTML runs through.
