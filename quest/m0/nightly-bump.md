# [M] Bump the rustc nightly, on a schedule

## Goal

The nightly every driver here links (`nightly/rust-toolchain.toml`, the nightly workspace's)
moves to a current one, with `flake.lock`'s rust-overlay bumped to name it. This quest recurs: the PR that finishes a run creates the next.

## Plan

Decided with the maintainer on 2026-11-12, in the quest audit: ✅ a recurring bump, in m0,
every six weeks, one Rust release cycle. Nothing ends the recurrence while a driver here
links `rustc_private`. The period is the maintainer's to change.

- Each run: bump the toolchain file, the launcher's `CHANNEL`
  (`nightly/driver/launch/src/lib.rs`, which `sh/canary.sh` rewrites with it), and the
  overlay, port every driver to rustc's changed
  internals and std's changed behavior, and pass `just gate`. Differential output must
  not change. A code snapshot that moves is a finding to explain in the PR, by its cause,
  before it is regenerated.
- Start by dispatching `canary.yml` on this run's branch
  (`gh workflow run canary.yml --ref <branch>`), which runs every module's checks and tests
  on the newest nightly rust-overlay names: its failures are this run's work list.
- `rustc-dev` ships the compiler's source under `lib/rustlib/rustc-src`, and `rust-src`
  ships std's; diff the old and new toolchains' trees to find what moved. `cargo fix
  --broken-code` applies most mechanical renames.
- `just ffi test drift` and `just ffi drift` name each std function the export's proofs rest on
  that stable now has otherwise. Review each into `ffi/tests/fixtures/drift.toml`, and drop the
  entries that no longer differ.
- The benchmark's own nightly in `flake.nix` is a corpus change that lands on its own
  (`bench/build/corpus.toml`); it is [TPDE](/quest/m3/tpde.md)'s to bump, not this
  quest's.
- The finishing PR re-creates this file at the same path with a `Scheduled` date six
  weeks later and carries forward what the run learned.
- Once [prebuilt rust2-ts releases](/quest/m4/ts-release/README.md) publish `rust2-driver-launch`,
  `rust2-driver`, and `rust2-ts` to crates.io, mark the bump commit breaking (`!:`) so `rust2-release`
  advances the shared-minor group to `0.(MINOR+1).0`.

What the 2026-10-15 to 2026-11-12 run learned:

- rustc internals: `GenericArgsRef` is gone and `GenericArgs` is a `Copy` value with no
  slice `Index` of a range (`as_slice`, `as_tcx_slice`); `ParamEnv::caller_bounds()` is an
  accessor (`.all_clauses(tcx).iter()`, with `CallerBoundsIterator`); `LayoutData::align`
  is an `Align`; tool attributes are `Attribute::Tool(AttrItem)` (`tcx.tool_attrs`), and a
  doc comment is `AttributeExt::doc_str_and_fragment_kind`.
- Expansion and std moved more than the compiler did, and only the differential tests
  caught it: derived `Debug` passes the type's and fields' names joined by spaces and,
  past four variants, indexes a joined string (`debug_c_like_enum_write_str`);
  `vec![x; n]` calls `from_elem_global`, and `vec::from_elem` became a stable wrapper over
  it; `panic!()`, `unreachable!()`, `unimplemented!()`, and `todo!()` call
  `*_default_msg`; `String`'s char collects reserve the size hint exactly, and
  `str::escape_default` specializes them; `Fuse` forwards `advance_back_by`;
  `EscapeDebug` drops its char once yielded; `IoSlice::advance` and `Ready` reword their
  panics; `Pattern` is an `unsafe trait`, and `Allocator` is stable.
- The tests missed one change that the review found: `Skip::advance_by(0)` takes no step,
  which only a non-fused iterator shows. Diff `rust-src`'s `library/` between the two
  toolchains and check each runtime-mirrored change against the ts runtime,
  rather than trusting a green differential run.

Public API: none.

## Scheduled

- 2026-12-24 - six weeks after the 2026-11-12 run
