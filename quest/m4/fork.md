# [XL] Waiting: a rustc and cargo fork

## Goal

Whether rust2 should carry its own rustc and cargo fork, installed as a rustup
toolchain so moq needs no code changes. This quest is the evidence ledger.
Later reports append their data points here.

## Plan

- The fork carries its changes itself rather than working through upstream.
- Measure each reason on moq's edits in the
  [build-speed benchmark](/bench/build/README.md).
- Code that follows moq's poll-first and thin-generics rules only gains
  more; it is never required.

### Reasons to fork

Each names what the fork changes, the measured gain on moq, and its source.

- **Early cutoff without positions in dependents' bodies.** Keep panic and
  debuginfo locations out of the generic and inline bodies dependents compile
  (for example, in a side table), keep the SVH and DefIndex stable when the API
  hash holds (as in [rust-lang/rust#158844](https://github.com/rust-lang/rust/issues/158844)),
  check at link that a skipped dependent's undefined symbols still resolve when
  share-generics exports change, and have cargo skip those dependents, including
  under pipelining ([rust-lang/cargo#17439](https://github.com/rust-lang/cargo/issues/17439)).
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
  Upstream's route on 2026-12-04: every step in
  [rust-lang/rust#158844](https://github.com/rust-lang/rust/issues/158844) is
  open, and its draft [rust-lang/rust#156940](https://github.com/rust-lang/rust/pull/156940)
  is unmerged. By that issue's own estimate, the draft's hash costs about 3% of a
  non-incremental build and about 25% of an incremental rebuild that changes
  nothing, and it disables upstream monomorphizations instead of checking
  symbols at link.

### Not reasons

- **A drop-in `RUSTC_WRAPPER` cutoff**, declined on 2026-10-25
  ([kixel-ai/rust2#70](https://github.com/kixel-ai/rust2/pull/70)):
  - it is unsound on stock rustc: a skipped dependent keeps its dependency's old
    SVH, so the next crate fails with E0460, and its rmeta encodes the
    dependency's DefIndex raw, which shifts;
  - caching, GC, and dedup are already in mbx, and cargo's cross-workspace cache
    goal is in progress;
  - its sound cutoff holds on 7% of moq-net edits
    ([kixel-ai/rust2#62](https://github.com/kixel-ai/rust2/pull/62)).

Public API: none until the fork has a consumer.

Decided 2026-11-11 (maintainer, /quest-unblock): the reasons above are not yet enough to pay
for a fork; this ledger stays, and the maintainer decides again once a later report adds
evidence (rejected: fork now; deleting the ledger).

Decided 2026-11-29 (maintainer, /quest-run): the 2026-11-29 measurement (a crate-level
cutoff saves at most 59% of a body edit's critical path, at best 2.4×) does not yet pay
for a fork; per-function compilation is the lever warm-edit's 100× needs, and upstream's
public API hash (rust-lang/rust#156940) and cargo early cutoff (rust-lang/cargo#17439)
remain open. The ledger stays (rejected: fork now; deleting the ledger).

## Waiting

- Maintainer: once a report adds a reason or a measured gain to this ledger after the
  2026-11-29 decision, decide whether the reasons to fork add up to enough to pay for
  maintaining one. An agent can only gather the evidence; the cost of carrying a fork is
  the maintainer's to weigh.

## Parked

- until a report adds a reason or a measured gain - none has since the 2026-11-29
  decision, and the two that would wait on outside parties: the
  [warm edit](/quest/m2/warm-edit.md)'s Blaze variant, on a Blaze release that builds
  moq-relay on x86-64 Linux, and [relink](/quest/m3/relink.md)'s measured cutoff, on
  rust-lang/rust#156940 and rust-lang/cargo#17439 reaching nightly. The report that
  adds the evidence deletes this item, which puts the decision under Waiting back
  before the maintainer.
