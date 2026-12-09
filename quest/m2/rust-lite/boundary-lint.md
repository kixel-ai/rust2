# [M] rust-lite crate-boundary monomorphization linter on rust2-driver

## Goal

Ship a `rustc_driver` linter on `driver/` that checks a workspace crate against `rust-lite` compile-CPU rules and emits spanned diagnostics for every un-allowed violation: unboxed `tokio::spawn` / `JoinSet::spawn` calls, unboxed crate-boundary `pub async fn` RPITs, `pub` generic functions/structs crossing crate boundaries without erasure, `#[derive(Serialize, Deserialize)]` on public cross-crate boundary types, and excessive distinct `std::collections::{BTreeMap,BTreeSet,HashMap,HashSet}` instantiations.

## Plan

- Build on `driver/`'s existing `rustc_driver` wrapper so it inspects resolved HIR/MIR/types rather than regexes and reports exact source spans.
- **Stable-Cargo suppression compatibility**: under stock `rustc`, an unregistered custom tool lint like `#[allow(rust_lite::unboxed_spawn)]` is a hard error (`E0710`). Register the tool inside the driver under a dedicated driver cfg (e.g. `--cfg rust_lite_lint`) and document `#[cfg_attr(rust_lite_lint, allow(rust_lite::..., reason = "..."))]` (the dylint pattern, with `unexpected_cfgs` check-cfg declared) so normal stable `cargo build` stays warning- and error-free.
- Rules directly target the 2026-12-09 spike's top measured CPU multipliers:
  - Unboxed `tokio::spawn` (`-79.1%` / `-84.0%` instructions when erased; 106 sites in `moq-relay`, 79 in `moq-tokio`).
  - Unboxed crate-boundary `pub async fn` (causes cross-crate coroutine re-codegen and `recursion_depth_exceeding_limit` warnings).
  - Un-erased `BTreeMap`/`HashMap` explosion (383+149 sites in `rust2-ffi`, 115+149 in `moq-net`).
  - Generic `serde` derives on cross-crate wire types (46.1% of `moq-auth` IR).
- Run against `moq` and `rust2-ffi` as a smoke check and verify zero false positives on already-erased boundaries (like `moq-net/src/transport/boxed.rs`).
