# [S] Delete the parked pure-Go translator (go/) to free the rust2-go package name

## Goal

Delete the parked pure-Go MIR translator under `go/`, remove its Cargo workspace member, Nix flake/dev-shell hooks, `justfile`, CI dispatch wiring, and remaining quest references to the deleted Go translator, freeing the `rust2-go` Cargo package name for Go FFI bindings in [ffi-split](/quest/m1/ffi-split/README.md).

Non-goals: building the new Go FFI crate (owned by [c-and-c-bindings](/quest/m1/ffi-split/c-and-c-bindings.md)) or revisiting pure-Go WASM/wazero bindings until a consumer asks.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ delete the parked `go/` translator and give the `rust2-go` package name to Go FFI bindings, superseding the 2026-11-07/2026-11-12 decisions in the deleted `quest/m4/go/` epic to keep `go/` parked (rejected: renaming `go/` to `rust2-go-trans`; naming Go FFI `rust2-cgo`).

- Delete `go/` (its benchmark numbers and spike report remain preserved in git history, last at [kixel-ai/rust2#643](https://github.com/kixel-ai/rust2/pull/643) and [kixel-ai/rust2#967](https://github.com/kixel-ai/rust2/pull/967)).
- Remove `"go"` and `"go/fixtures/*"` from root `Cargo.toml`, remove `go` module/targets from `justfile`, `flake.nix`, `sh/dispatch.sh`, `.github/workflows/`, and update `README.md` / `Cargo.lock`.
- Clean up stale quest references to the deleted pure-Go translator in `quest/m0/nightly-bump.md` (runtime check line), `quest/m2/ts-release/cli-ergonomics.md` (drop `rust2-go` driver target and pin `go/src/lower/names.rs` example to git history or replace it), `quest/m2/wasm/README.md`, `quest/m3/README.md` (lines 42 and 137), and `quest/m3/ts-rustlantis.md` (`go/fixtures/order` reference).
- This also supersedes `quest/m0/go-fixtures-cold.md` (deleted in the plan PR) and closes its cold-build fixture timeout issues.

## Closes

- [#1273](https://github.com/kixel-ai/rust2/issues/1273)
- [#1288](https://github.com/kixel-ai/rust2/issues/1288)
