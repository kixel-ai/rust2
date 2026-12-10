# [M] Measure moq's patched crate2nix release builds and evaluate a vango Nix release bridge

## Goal

Re-measure `moq`'s current `crate2nix` Nix release builds (`moq-relay`, `moq-cli`) against `cargo-mbx` after `moq`'s shipped `nix/crates.nix` overlay (which already added `-C linker-plugin-lto` for fat-LTO-only dependencies and `-C opt-level=0` for proc-macros and `build.rs`), update [bench/build/README.md](/bench/build/README.md#nix-builds-for-moq), and, if a meaningful instruction or maintenance gap remains over `cargo-mbx`, bridge `moq`'s Nix release builds through `vango` + `mbx` (or close any residual `buildRustCrate` host/target overlap) to match `cargo-mbx` while retiring generated `rs/Cargo.nix`.

Non-goals: weakening Nix sandbox reproducibility on published release artifacts without an explicit maintainer decision; replacing `vango`'s core dev/test focus in [vango](/quest/m1/vango/README.md) without maintainer approval; migrating `rust2` itself (which does not use `crate2nix` or `Cargo.nix`).

## Plan

Historical baseline in [bench/build/README.md](/bench/build/README.md#nix-builds-for-moq) (`moq` `011402e`, 2026-10-25/26, billions of retired instructions, before `just bench-nix` was deleted):

- `crane`: `14,756G` total (`clean` `3,681G`, `second-package` `5,926G`, `edit-hub` `1,365G`, `lock-bump` `3,681G`).
- `crate2nix` (unpatched October baseline): `14,538G` total (`clean` `4,672G`, `second-package` `6,999G`, `edit-hub` `1,509G`, `lock-bump` `1,255G`), +50% over `cargo-mbx` overall.
- `crane-mbx`: `9,894G` total (`clean` `3,377G`, `second-package` `3,945G`, `edit-hub` `1,351G`, `lock-bump` `1,123G`).
- `cargo-mbx`: `9,692G` total (`clean` `3,378G`, `second-package` `3,924G`, `edit-hub` `1,276G`, `lock-bump` `1,113G`).

Current state in `moq-dev/moq` (post-October):

- `moq` moved its release packages (`moq-relay`, `moq-cli`, `moq-bench`, `moq-boy`, `libmoq`, `moq-gst`) onto `crate2nix` (`rs/Cargo.nix` + `nix/crates.nix` + `nix/overlay.nix`).
- `moq/nix/crates.nix:95-150` ALREADY applies `-C opt-level=0` to proc-macros and `build.rs` and `-C linker-plugin-lto` (bitcode-only emission) to non-host dependencies under fat LTO, addressing the unpatched October `-O3` + machine-code cause noted in `bench/build/README.md:230`.
- What remains unmeasured and unaddressed: (1) current retired instructions for `moq`'s patched `nix/crates.nix` vs `cargo-mbx` (`just bench-nix` was deleted and `bench/build/README.md` still shows only the unpatched October numbers), (2) shared host/target crates in `crates.nix`'s `hostKeys` (which still compile native `-O3` machine code because `crate2nix` emits one derivation for both host and target sides), (3) `crate2nix`'s Nix sandbox bypassing `mbx` (no sharing with dev/CI compile caches), and (4) maintaining generated `rs/Cargo.nix` in `moq`.

Implementation steps once the maintainer decision below is settled:

1. Restore a rerunnable Nix release benchmark script (replacing deleted `just bench-nix`) measuring `moq`'s current `nix/crates.nix` release builds (`moq-relay`, `moq-cli`) against `cargo-mbx` across `clean`, `second-package`, `edit-hub`, and `lock-bump`, and record the updated numbers in [bench/build/README.md](/bench/build/README.md#nix-builds-for-moq).
2. Execute the maintainer-selected path below:
   - **Measure first, then bridge Nix release artifacts from `vango` + `mbx` if a material gap remains (Recommended):** widen `vango`'s scope ([graph-and-cache](/quest/m1/vango/graph-and-cache.md)) to release profiles and Nix artifact generation (admitting this as an `m2` build-CPU exception alongside `vango`/`rust-lite`/`mir-vm` in `quest/README.md`), sharing release compilations with `mbx` / Nix binary caches and retiring `moq`'s generated `rs/Cargo.nix`.
   - **Measure and keep `moq`'s patched `crate2nix` only:** update `bench/build/README.md` with current numbers and fix only residual `moq/nix/crates.nix` gaps (such as separating host vs target derivations for shared `hostKeys` crates) without widening `vango` into release/Nix builds.
   - **Re-evaluate `crane-mbx` (`9,894G`, within 2% of `cargo-mbx` with no `Cargo.nix`):** only if the maintainer chooses to revisit the 2026-10-26 `crate2nix` direction and allow a mounted `mbx` store inside Nix release builds.

## Waiting

- Maintainer: choose the scope for `moq`'s Nix release builds (given `moq/nix/crates.nix` already shipped `-C linker-plugin-lto` and `-C opt-level=0` host builds after the October `14,538G` vs `9,692G` benchmark, and widening `vango` to release/Nix builds expands `quest/m1/vango`'s dev/test charter and adds an `m2` build-CPU exception in `quest/README.md`)
  - Benchmark current `moq/nix/crates.nix` vs `cargo-mbx`, then widen `vango` + `mbx` to drive `moq`'s Nix release artifacts if a material gap remains (Recommended) - quantifies the real post-overlay gap first, and if `mbx` sharing or retiring `rs/Cargo.nix` pays off, unifies dev/test and release builds under `vango`
  - Benchmark current `moq/nix/crates.nix` and keep `crate2nix` (fix residual `hostKeys` overlap only, do not widen `vango`) - preserves `vango`'s strict dev/test focus and Nix sandbox purity with minimal effort
  - Drop `crate2nix` for `crane-mbx` - matches `cargo-mbx` within ~2% (`9,894G`) with no new `vango` release machinery, at the cost of mounting an `mbx` store into Nix release builds and reversing the 2026-10-26 `crate2nix` decision

## Related

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m1/vango/graph-and-cache.md) - core `vango` DAG and cache engine if the `vango` release bridge is selected
- [Fix profile precedence and panic=abort split in vango](/quest/m1/vango/profiles-and-abort.md) - host vs target optimization profiles in `vango`
- [vango: Cargo replacement over stock rustc](/quest/m1/vango/README.md) - parent `vango` dev/test epic
