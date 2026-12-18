# [XL] Waiting: a rustc fork

## Goal

Whether rust2 should carry its own `rustc` fork, installed as a rustup
toolchain so moq needs no code changes. This quest is the evidence ledger for
`rustc`-only changes; Cargo replacement moved to [vango](/quest/m1/vango/README.md).
Later reports append their data points here.

## Plan

- The fork carries its `rustc` changes itself rather than working through upstream.
- Measure each reason on moq's builds and edits in the
  [build-speed benchmark](/bench/build/README.md) by **retired instructions / CPU time**
  as well as wall time (fleet-wide agentic CPU caps parallel agents).
- Code that follows moq's poll-first and [rust2-lite](/nightly/driver/lite/README.md)
  rules only gains more; it is never required.

### Reasons to fork rustc

Each names what the fork changes, the measured gain on moq, and its source.

- **Early cutoff without positions in dependents' bodies.** Keep panic and
  debuginfo locations out of the generic and inline bodies dependents compile
  (for example, in a side table), keep the SVH and DefIndex stable when the API
  hash holds (as in [rust-lang/rust#158844](https://github.com/rust-lang/rust/issues/158844)),
  check at link that a skipped dependent's undefined symbols still resolve when
  share-generics exports change, and pair with [vango](/vango/README.md#splice-body-only-edits)
  to skip those dependents. (Note 2026-12-09: for non-generic, non-`#[inline]`,
  non-downstream-instantiated sync body edits into already-linked binaries,
  [vango's ELF CGU and surgical overlay splicer](/vango/README.md#splice-body-only-edits)
  bypasses `.rmeta` `DefIndex`/SVH `E0460` at the ELF object level without forking
  `rustc`, and [canonical-mount seeded incremental](/vango/README.md#build-with-vango)
  fixes fresh-worktree first-edit incremental reuse on stock stable `rustc 1.98.1`; re-measure
  how much `.rmeta` early cutoff still matters after both land.)
  Gain: the replay estimates a cutoff holds on about 65 of 250 non-test moq-net
  edits in dev (26%), up from a sound 18 (7%), but on only 7 of 84 async edits
  ([kixel-ai/rust2#62](https://github.com/kixel-ai/rust2/pull/62)). The
  estimate approximates the side table with `debug = 0` and
  `-Z location-detail=none`, which no differential test covers, so the fork's
  semantics need their own before this counts as sound. Each skip saves at most
  about 56% of the edit: the dependents' share of its critical path, minus the
  final link ([relink](/quest/m3/relink.md)).
  Measured again on 2026-11-29 at the benchmark's current moq pin
  ([build benchmark](/bench/build/README.md#edit-to-run)):
  a skip saves at most 59% of the sync body edit's 6.45 s critical path and 56%
  of the async one's 9.42 s, so at best 2.4× on an edit that takes warm Cargo
  5.2 to 6 s to build and run. The 100× that quest aims for leaves about 25 ms
  beside moq-relay's own 31 ms to reach the edited code, which only compiling
  the changed functions alone can meet, not a crate-level cutoff.
  Context, not a gain: by [rust-lang/rust#158844](https://github.com/rust-lang/rust/issues/158844)'s
  own estimate, upstream's draft hash costs about 3% of a non-incremental build
  and about 25% of an incremental rebuild that changes nothing, and it disables
  upstream monomorphizations instead of checking symbols at link.
  **Post-poll-first update (2026-12-09, `moq` `ee5ac74371`, `rustc 1.102.0-nightly`)**:
  replaying 15 recent non-breaking `moq-net` bugfix commits with a header-only `.rmeta`
  stub (stripping spans, private bodies, private MIR, and non-inline concrete MIR, leaving
  only publicly reachable generic/inline/coroutine MIR—only 6.8% of `moq-net --no-default-features`
  MIR statements, 0 public coroutines):
  - **On `moq-relay`'s current `async`-enabled `moq-net` build**: cutoff holds on **0/15 (0.0%)** stock `.rmeta` and **5/15 (33.3%)** header-only stub. Each hit skips 6 downstream crates in `moq-relay`, saving **56–72%** of edit CPU (**19.5s** of 32.5s CI `build`, **7.5s** of 13.2s CI `check`, **6.3s** of 8.8s dev `build`, minus ~0.3–1.1s final link).
  - **Core-only (`moq-net --no-default-features`)**: cutoff rises to **3/15 (20.0%)** stock `.rmeta` and **7/15 (46.7%)** header-only stub (**7/9 = 77.8%** of API-preserving commits; the remaining 2/9 changed public generic/inline bodies or shifted `line!()`/`panic!` constants inside public inline MIR, confirming the panic-location side table is still required). `moq-relay` only realizes this higher rate if `moq-net`'s async sessions (`Server`, `Session`, `Client`) move into a separate downstream adapter crate (`moq-dev/moq#11226`); turning `async` off by default alone still leaves `moq-relay` enabling it.
  - **Architecture reference (2026-12-18, `anthropics/rattle`):** Rattle hits its export-cutoff design by storing item-relative syntax spans (counting from the start of each item, as in `rust-analyzer`, rather than file byte offsets) and splitting crate outputs into full `bodies` vs. downstream-reachable `export` MIR (`rattle export`)—a concrete blueprint for keying the panic/debug location side table by `(DefId, item-relative offset)` and separating exported generic/inline MIR from crate metadata.

- **Split `Options::dep_tracking_hash` for same-profile sequential `check` → `build` incremental frontend reuse.**
  Added 2026-12-09 from the tiered-pipeline CPU spike on `moq` (`ee5ac74371`, `rustc 1.102.0-nightly`):
  - Stock `rustc` rejects `query-cache.bin` (0% reuse) on every transition across `--emit=metadata` → `--emit=metadata,link`, `clippy-driver`, `-W`, `-C debuginfo`, and `-C opt-level=0` → `3` because `Options::dep_tracking_hash()` folds all tracked flags into one session header hash.
  - Separating frontend options from `--emit` lets already-persisted `typeck_root` (`7.63G` ins / `26.5%` of `check` on `moq-net` async; `3.15G` / `26.3%` on `--no-default-features`, ~10–14% of `dev build` CPU) survive across **separate sequential `vango check` → `vango build` commands** of the same profile (`cfg`, `debug-assertions`, and `overflow-checks` identical). Neither pre-steal `mir_built` nor `mir_borrowck`'s return value is persisted on disk today (MIR lowering during `build` must recompute them unless the fork also persists them), `parse`/`expand`/`resolve`/`lower_to_hir` (~13% of `check`) still reruns to fingerprint HIR, inline `#[cfg(test)]` still splits ASTs (`moq-dev/moq#11227`), and standard `dev` → `release` cannot reuse frontend state on any current `moq` or `rust2` profile pair because `release` turns off `debug-assertions`, `overflow-checks`, and `incremental`.
  - Both `moq` and `rust2` already fuse `clippy-driver` into test builds on stock Cargo (`RUSTC_WORKSPACE_WRAPPER=clippy-driver`, as [vango does](/vango/README.md#build-with-vango)), so only sequential `check` → `build` reuse remains a `rustc`-fork lever.

- **Path-canonical `-C incremental` and deterministic incremental `.rlib` object names (cross-OS incremental sharing).**
  Added 2026-12-10 (maintainer, `/quest-plan` `vango-cache`): ✅ keep [vango-cache](/quest/m0/vango-cache/README.md) on stock `rustc` first (using Linux unprivileged mount namespaces for cross-worktree seeded incremental) and evaluate these two surgical `rustc` patches once live fleet hit rates are measured (rejected: shipping a custom patched `rustc` toolchain from day one).
  - **Path-canonical `-C incremental` (`-Z incremental-canonical-root`):** `rustc` hashes real `cwd` and `--out-dir` into its incremental session and dep-graph fingerprints, blocking cross-worktree incremental seeding on macOS (`mini`, `kixtop`) and Windows, which lack Linux mount namespaces. Normalizing checkout/output roots inside `rustc_incremental` unlocks cross-worktree seeded incremental on all three OSes.
  - **Deterministic CGU object names inside incremental `.rlib`s:** stock `rustc` assigns session-dependent object member names inside `.rlib` archives compiled with `-C incremental`, changing downstream archive hashes even when codegen is identical. Stabilizing member naming lets downstream crates hit the shared cache cleanly after an incremental rebuild.

- **Dev-mode polymorphic generics / MIR-level erasure inside rustc (ceiling above library-level rust-lite).**
  Added 2026-12-09 from the `rust-lite` CPU spike on `moq` (`ee5ac74371`, `rustc 1.102.0-nightly`):
  - `moq_net` instantiates 35,599 mono items (71.8% multi-inst; `alloc::btree` 22.4% + `hashbrown` 6.7%), `moq_relay` 9,807 (68.3% multi-inst; `tokio::spawn` 16.5%), `moq_tokio` 20,534 (60.1% multi-inst), and `moq_auth` spends 46.1% of its LLVM IR in generic `serde`.
  - Library-level erasure prototypes cut retired compile instructions **-67.8% to -83.3%** (`DevBTreeMap`), **-79.1% to -84.0%** (`spawn_erased`), and **-77.4% to -79.3%** (static `FieldDesc` reflection), and `panic = "abort"` cuts non-incremental warm workspace/test rebuilds **-17.3% to -19.8%** (incremental edits -1% to -2%; cold: -7.1% `build`, +9.0% `test-build`).
  - The [rust2-lite](/nightly/driver/lite/README.md) linter (all of `rust-lite` left after dropping `erased-collections` and `reflection-json`) captures crate-boundary async/spawn monomorphization without a `rustc` fork, while collection and third-party generics (`std`/`alloc`/`tokio`/`hyper`/`h2`/`axum`/`serde_json`) remain un-erased unless `rustc` itself supports dev-mode polymorphic codegen (e.g. reviving/extending MIR polymorphization or dictionary-passing generics for `opt-level = 0`). Re-evaluate whether the residual monomorphization justifies a `rustc` fork after moq adopts [rust2-lite](/nightly/driver/lite/README.md) ([moq-dev/moq#11224](https://github.com/moq-dev/moq/issues/11224)) and [vango](/quest/m1/vango/README.md) lands.
  - **Architecture reference (2026-12-18, `anthropics/rattle`):** pure polymorphic dev binaries risk slowing down test execution; Rattle's `passes/quick-specialize` avoids that cliff by giving each non-generic function a deterministic fuel budget (`N * (size + 64)`), specializing its first copy and hot-loop callees in one walk and falling back to shared polymorphic code past the budget, with deterministic symbol names so crates/threads share copies without coordination.

### Not reasons

- **Single-compile `--test --crate-type rlib` (`-Z test-rlib`)**, evaluated 2026-12-09:
  - Stock `rustc --test` forces `vec![CrateType::Executable]` in `rustc_interface/src/passes.rs::collect_crate_types` (`needs_metadata() == false`), so `--test` cannot emit a linkable `.rlib`.
  - On stock stable `moq` (which has no `rustc-dev`), every crate keeps duplicate `lib` + `lib --test` compiles; a fork toolchain shipping `rustc-dev` would already enable [vango's private-visibility overlay](/vango/README.md#unit-tests-over-the-library) on strictly additive `#[cfg(test)]` crates without `-Z test-rlib`.
  - For the non-additive crates the overlay cannot cover (`moq-quic`, `moq-tokio`, `moq-relay`, `moq-congestion`, `moq-auth`, `moq-net`, `cargo-swole`), `#[cfg(test)]` / `#[cfg(not(test))]` / `#[cfg_attr(test, ...)]` alters struct layouts, APIs, or runtime behavior (e.g. `moq-quic` switches from OS-backed randomness in normal builds to a deterministically seeded generator under `cfg(test)`). Linking a `cfg(test)` `.rlib` into downstream integration tests, binaries, or `vango build` would silently change their behavior (making key generation deterministic in `moq-relay`), while keeping both a normal `.rlib` and a `cfg(test)` `.rlib` eliminates the duplicate-compile savings. It is therefore not a sound reason to fork `rustc`.

- **A drop-in `RUSTC_WRAPPER` cutoff**, declined on 2026-10-25
  ([kixel-ai/rust2#70](https://github.com/kixel-ai/rust2/pull/70)):
  - it is unsound on stock rustc: a skipped dependent keeps its dependency's old
    SVH, so the next crate fails with E0460, and its rmeta encodes the
    dependency's DefIndex raw, which shifts;
  - caching, GC, and dedup are already in mbx, and [vango](/quest/m1/vango/README.md)
    replaces Cargo directly;
  - its sound cutoff holds on 7% of moq-net edits
    ([kixel-ai/rust2#62](https://github.com/kixel-ai/rust2/pull/62)).

- **Forking `rustc` for a token-stream proc-macro expansion cache**, measured 2026-12-09:
  - Proc-macro *expansion* is only **0.3%** of clean `moq-relay` self-time (`0.65s`), while *compilation* of proc-macro crates + `syn`/`quote`/`proc-macro2` is **15.6%** (`29.95 CPU-s`).
  - `mbx 2.0.0` already caches proc-macros 100% locally (418/418 hits on a second fresh target dir); on warm edits of a 25-struct `serde_derive` crate, caching expanded output saves **3.4%** (`4.16G -> 4.02G` ins) because the rest of the crate's typecheck/mono/codegen dominates warm rebuilds.
  - Cold cross-host proc-macro elision belongs in the build orchestrator, not a `rustc` fork. Measured on 2026-12-12 ([proc-macro subtree](/bench/build/README.md#proc-macro-subtree)), vango's remote cache already elides the subtree for hosts of a triple with matching toolchain and Cargo home paths, leaving at most about 710 CPU-s every six months of cold moq-relay builds on other triples, which [WASM proc macros](/quest/m3/vango-wasm-proc-macros.md) would remove upstream's way.

- **Forking `rustc` to skip borrow checking or execute MIR**, measured 2026-12-09:
  - Unconditionally skipping `mir_borrowck` for native `dev build` ICEs in `rustc_hir_analysis::collect::type_of::opaque` because `mir_borrowck` resolves `DefinitionSiteHiddenType` for every `async fn` and RPIT opaque, and smart skipping (keeping opaque-defining fns: 241 in `moq-net` async = **35.6%** of borrowck / `1.40s`, or 33 in `--no-default-features` = `46ms`) cuts `check` CPU by only **15.8–20.1%** and native `dev build` CPU by `<8%` (swamped by LLVM and monomorphization).
  - [Checked MIR execution](/vango/README.md#mir-library-tests) runs after full analysis on stock nightly `rustc_driver` and requires no fork.

- **Forking `rustc` for dev-to-release `TypedMIR` / bitcode reuse**, measured 2026-12-09:
  - Release CPU is overwhelmingly LLVM `-O3` and LTO: `moq-net --no-default-features --release` (`28.93s` / `256.2G`, `lto="fat"`, `cgu=1`) spends ~92% in backend and only ~8% (`2.4s`) in frontend (`moq-net --features async --release`: `48.71s` / `376.9G`); `rust2-ffi` (`opt-level=3`) spends 80% (`22.3s` of `28.5s`) in backend vs 17% (`4.9s`) in frontend.
  - Dev `opt-level=0` bitcode is semantically incompatible with release `-O3` (`debug_assertions`, `overflow_checks`, MIR opts), and even cross-process pre-opt `TypedMIR` serialization caps release savings at 8 to 17%, which does not justify carrying a `rustc` fork.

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
`rustc`-only fork, splitting Cargo replacement into [vango](/quest/m1/vango/README.md) (promoted to `m1`)
alongside `rust-lite` in `m2` (rejected: keeping parked;
combining `vango` and a `rustc` fork from day one).

## Waiting

- Maintainer: once [vango-cache](/quest/m0/vango-cache/parity-and-cutover.md), `vango`, and `rust-lite` establish the stock-`rustc` fleet hit-rate and build-speed ceiling, decide
  whether the remaining `rustc`-only reasons above (stable `DefIndex`/SVH header-only
  `.rmeta` early cutoff, split `Options::dep_tracking_hash` for same-profile sequential
  `check` -> `build` frontend reuse, path-canonical `-C incremental` plus deterministic
  incremental `.rlib` object names for cross-OS incremental sharing, or dev-mode
  polymorphic generics for third-party crates) pay for carrying a `rustc` fork.
  - Keep stock `rustc` (Recommended) - avoid compiler-fork maintenance unless residual cross-OS incremental or third-party CPU justifies it
  - Fork `rustc` - take on compiler upkeep for path-canonical `-C incremental` + deterministic incremental `.rlib`s, MIR-level polymorphic generics, stable `DefIndex`/SVH cutoff, and split `Options::dep_tracking_hash` reuse

## Required

- [Benchmark vango-cache parity against mbx 2.0 and file fleet cutover issues](/quest/m0/vango-cache/parity-and-cutover.md) - establishes stock-`rustc` fleet cache hit rates across Linux, macOS, and Windows
- [vango: Cargo replacement over stock rustc](/quest/m1/vango/README.md) - establishes the stock-`rustc` build-orchestrator ceiling
