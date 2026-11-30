# [L] Shorten the edit to usable generated output

## Goal

A Rust edit reaches a working FFI caller, TypeScript caller, or checked Lean
translation sooner. Measure each independently and aim for 100× under the
[performance plan](/quest/README.md#plan).
For each route, finish at 100× or after shipping the worthwhile gain and
measuring which stage still determines the time to usable output.

## Plan

[The generation benchmark](/bench/generation/README.md) replays a private body edit and a
public signature change on each route and times every stage to the consumer's correct
result. The drivers now keep the analyzed package's incremental state across edits: with
incremental compilation on, a Lean body edit's translation fell from 7.2 s to 1.7 s (the
whole route from 11.6 s to 6.3 s, or 2.6 s with only changed modules rechecked, as `lake`
would), and the TypeScript route from 9.7 s to 6.3 s. What remains:

- **FFI**: an export whose bindings are generated from what the last one's were, as after a
  body edit, now reuses them, so the facade's compile fell from 6.9 to 2.6 s. What sets the
  time now ([results](/bench/generation/README.md#results)): a signature edit still generates
  every binding, about 5.5 s, of which Node, Dart, and React Native take about 1 s each, and
  `doc::links` rebuilds its index for every file it renders; the dev glue build recompiles
  moq-net and every moq crate above it, and writes a 417 MB `libmoq.a` and links a 137 MB
  `libmoq.so` every time, both crate types and full debug info; the C caller's link of that
  archive takes 3.6 s. In `ffi-release`, the glue's fat-LTO build, 260 to 420 s an edit, sets
  the time. The check cannot share its compilation with the glue's build: it emits metadata
  alone, under the release profile, with `-Z` flags the leaf proofs need and only the
  exporter's nightly takes, while the glue builds code with the rustc cargo resolved, in the
  caller's profile. On a shared host, mbx's scheduler gates compiles on
  memory pressure for minutes, which is the host's, not the route's
  ([mbx-test-pool](/quest/m0/mbx-test-pool.md) tracks its whole-pool test reservations).
- **TypeScript**: rust2-ts's own lowering, writing, and `tsc` check are about 4 s of the 5.5 s
  translation. Profile them on the body edit before choosing.
- **Lean**: `Rust.lean`, which no edit changes, is rechecked on every run for 2 to 4 s; the
  translation's 1.7 s is near the incremental check of moq-net.
- **Proof**: the benchmark checks each consumer's result against values worked out by hand,
  not against native Rust run on the edited source, and replays no edit in a dependency,
  which the reused output depends on (kio for Lean, which the pinned checkout takes from git,
  so it needs a path checkout). The replay of native outcomes `just driver lean-moq` adds is
  unmeasured.

Decided by the coordinator on 2026-11-29 while the maintainer was away, open to the maintainer
at review ([#1109](https://github.com/kixel-ai/rust2/pull/1109)):

- rust2-ts and rust2-lean set `CARGO_INCREMENTAL=1` for their own check unless the caller set
  it, so the gain holds on hosts whose cargo config turns incremental compilation off, as the
  dotfiles' `build.incremental = false` does for mbx. Rejected: dropping the dotfiles' setting;
  leaving it off.
- The Lean and TypeScript gains land now, and this quest keeps the work above. Rejected:
  holding them until the FFI route gains.

Decided 2026-11-29 (maintainer, /quest-run on
[#1125](https://github.com/kixel-ai/rust2/pull/1125#issuecomment-7264647067)):

- ✅ Drop the lever of sharing one compilation between the check and the glue's build, since
  the two never produce a shareable artifact. Rejected: prototyping a dev-only export that
  skips the leaf proofs and builds with the glue's flags.
- ✅ Land the export's reuse now, and keep the dev build, link, signature-edit generation, and
  release LTO levers here. Rejected: holding #1125 until the dev build or link gains too.
