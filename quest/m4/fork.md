# [XL] Waiting: a rustc fork

## Goal

Whether rust2 should carry its own `rustc` fork, installed as a rustup
toolchain so moq needs no code changes. This quest is the evidence ledger for
`rustc`-only changes; Cargo replacement moved to [vango](/quest/m2/vango/README.md).
Later reports append their data points here.

## Plan

- The fork carries its `rustc` changes itself rather than working through upstream.
- Measure each reason on moq's builds and edits in the
  [build-speed benchmark](/bench/build/README.md) by **retired instructions / CPU time**
  as well as wall time (fleet-wide agentic CPU caps parallel agents).
- Code that follows moq's poll-first and [rust-lite](/quest/m2/rust-lite/README.md)
  rules only gains more; it is never required.

### Reasons to fork rustc

Each names what the fork changes, the measured gain on moq, and its source.

- **Early cutoff without positions in dependents' bodies.** Keep panic and
  debuginfo locations out of the generic and inline bodies dependents compile
  (for example, in a side table), keep the SVH and DefIndex stable when the API
  hash holds (as in [rust-lang/rust#158844](https://github.com/rust-lang/rust/issues/158844)),
  check at link that a skipped dependent's undefined symbols still resolve when
  share-generics exports change, and pair with [vango](/quest/m2/vango/test-consolidation-and-cutoff.md)
  to skip those dependents.
  Gain: the replay estimates a cutoff holds on about 65 of 250 non-test moq-net
  edits in dev (26%), up from a sound 18 (7%), but on only 7 of 84 async edits
  ([kixel-ai/rust2#62](https://github.com/kixel-ai/rust2/pull/62)). The
  estimate approximates the side table with `debug = 0` and
  `-Z location-detail=none`, which no differential test covers, so the fork's
  semantics need their own before this counts as sound. Each skip saves at most
  about 56% of the edit: the dependents' share of its critical path, minus the
  final link ([relink](/quest/m3/relink.md)).
  Measured again on 2026-11-29 at the benchmark's current moq pin, for the
  [warm edit](/quest/m2/warm-edit.md) ([build benchmark](/bench/build/README.md#edit-to-run)):
  a skip saves at most 59% of the sync body edit's 6.45 s critical path and 56%
  of the async one's 9.42 s, so at best 2.4× on an edit that takes warm Cargo
  5.2 to 6 s to build and run. The 100× that quest aims for leaves about 25 ms
  beside moq-relay's own 31 ms to reach the edited code, which only compiling
  the changed functions alone can meet, not a crate-level cutoff.
  Context, not a gain: by [rust-lang/rust#158844](https://github.com/rust-lang/rust/issues/158844)'s
  own estimate, upstream's draft hash costs about 3% of a non-incremental build
  and about 25% of an incremental rebuild that changes nothing, and it disables
  upstream monomorphizations instead of checking symbols at link.

- **Dev-mode polymorphic generics / MIR-level erasure inside rustc (ceiling above library-level rust-lite).**
  Added 2026-12-09 from the `rust-lite` CPU spike on `moq` (`ee5ac74371`, `rustc 1.102.0-nightly`):
  - `moq_net` instantiates 35,599 mono items (71.8% multi-inst; `alloc::btree` 22.4% + `hashbrown` 6.7%), `moq_relay` 9,807 (68.3% multi-inst; `tokio::spawn` 16.5%), `moq_tokio` 20,534 (60.1% multi-inst), and `moq_auth` spends 46.1% of its LLVM IR in generic `serde`.
  - Library-level erasure prototypes cut retired compile instructions **-67.8% to -83.3%** (`DevBTreeMap`), **-79.1% to -84.0%** (`spawn_erased`), and **-77.4% to -79.3%** (static `FieldDesc` reflection), and `panic = "abort"` cuts workspace/test builds **-17.3% to -21.4%**.
  - Library-level [rust-lite](/quest/m2/rust-lite/README.md) captures our own crates without a `rustc` fork, while **third-party crates' internal generics** (`std`/`alloc`/`tokio`/`hyper`/`h2`/`axum`/`serde_json`) remain un-erased unless `rustc` itself supports dev-mode polymorphic codegen (e.g. reviving/extending MIR polymorphization or dictionary-passing generics for `opt-level = 0`). Re-evaluate whether the residual third-party monomorphization justifies a `rustc` fork after [rust-lite](/quest/m2/rust-lite/README.md) and [vango](/quest/m2/vango/README.md) land.

### Not reasons

- **Single-compile `--test --crate-type rlib` (`-Z test-rlib`)**, evaluated 2026-12-09:
  - Stock `rustc --test` forces `vec![CrateType::Executable]` in `rustc_interface/src/passes.rs::collect_crate_types` (`needs_metadata() == false`), so `--test` cannot emit a linkable `.rlib`.
  - On stock stable `moq` (which has no `rustc-dev`), every crate keeps duplicate `lib` + `lib --test` compiles; a fork toolchain shipping `rustc-dev` would already enable [vango's private-visibility overlay](/quest/m2/vango/dedup-lib-test.md) on strictly additive `#[cfg(test)]` crates without `-Z test-rlib`.
  - For the non-additive crates the overlay cannot cover (`moq-quic`, `moq-tokio`, `moq-relay`, `moq-congestion`, `moq-auth`, `moq-net`, `cargo-swole`), `#[cfg(test)]` / `#[cfg(not(test))]` / `#[cfg_attr(test, ...)]` alters struct layouts, APIs, or runtime behavior (e.g. `moq-quic` switches from OS-backed randomness in normal builds to a deterministically seeded generator under `cfg(test)`). Linking a `cfg(test)` `.rlib` into downstream integration tests, binaries, or `vango build` would silently change their behavior (making key generation deterministic in `moq-relay`), while keeping both a normal `.rlib` and a `cfg(test)` `.rlib` eliminates the duplicate-compile savings. It is therefore not a sound reason to fork `rustc`.

- **A drop-in `RUSTC_WRAPPER` cutoff**, declined on 2026-10-25
  ([kixel-ai/rust2#70](https://github.com/kixel-ai/rust2/pull/70)):
  - it is unsound on stock rustc: a skipped dependent keeps its dependency's old
    SVH, so the next crate fails with E0460, and its rmeta encodes the
    dependency's DefIndex raw, which shifts;
  - caching, GC, and dedup are already in mbx, and [vango](/quest/m2/vango/README.md)
    replaces Cargo directly;
  - its sound cutoff holds on 7% of moq-net edits
    ([kixel-ai/rust2#62](https://github.com/kixel-ai/rust2/pull/62)).

- **Forking `rustc` for a token-stream proc-macro expansion cache**, measured 2026-12-09:
  - Proc-macro *expansion* is only **0.3%** of clean `moq-relay` self-time (`0.65s`), while *compilation* of proc-macro crates + `syn`/`quote`/`proc-macro2` is **15.6%** (`29.95 CPU-s`).
  - `mbx 2.0.0` already caches proc-macros 100% locally (418/418 hits on a second fresh target dir); on warm edits of a 25-struct `serde_derive` crate, caching expanded output saves **3.4%** (`4.16G -> 4.02G` ins) because the rest of the crate's typecheck/mono/codegen dominates warm rebuilds.
  - Cold cross-host proc-macro elision belongs in the build orchestrator ([vango proc-macro elision](/quest/m2/vango/proc-macro-elision.md)) and upstream `-Z wasm-proc-macros` (`wasm32-wasip2`), not a `rustc` fork.

Public API: none until the fork has a consumer.

Decided 2026-11-11 (maintainer, /quest-unblock): the reasons above are not yet enough to pay
for a fork; this ledger stays, and the maintainer decides again once a later report adds
evidence (rejected: fork now; deleting the ledger).

Decided 2026-11-29 (maintainer, /quest-run): the 2026-11-29 measurement (a crate-level
cutoff saves at most 59% of a body edit's critical path, at best 2.4×) does not yet pay
for a fork; per-function compilation is the lever warm-edit's 100× needs, and upstream's
public API hash (rust-lang/rust#156940) and cargo early cutoff (rust-lang/cargo#17439)
remain open. The ledger stays (rejected: fork now; deleting the ledger).

Decided 2026-12-09 (maintainer, `/quest-plan`): ✅ unpark this ledger and narrow it to a
`rustc`-only fork, splitting Cargo replacement into [vango](/quest/m2/vango/README.md) in
`m2` alongside [rust-lite](/quest/m2/rust-lite/README.md) (rejected: keeping parked;
combining `vango` and a `rustc` fork from day one).

## Required

- [vango: Cargo replacement over stock rustc](/quest/m2/vango/README.md) - establishes the stock-`rustc` build-orchestrator ceiling
- [rust-lite: dev-erased primitives and zero-syn reflection](/quest/m2/rust-lite/README.md) - establishes the library-level monomorphization ceiling

## Waiting

- Maintainer: once `vango` and `rust-lite` establish the stock-`rustc` ceiling, decide
  whether the remaining `rustc`-only reasons above (stable `DefIndex`/SVH early cutoff, or
  dev-mode polymorphic generics for third-party crates) pay for carrying a `rustc` fork.
  - Keep stock `rustc` (Recommended) - avoid compiler-fork maintenance unless residual third-party CPU justifies it
  - Fork `rustc` - take on compiler upkeep for MIR-level polymorphic generics and stable `DefIndex`/SVH cutoff
