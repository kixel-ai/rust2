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
  body edit, now reuses them, so the facade's compile fell from 6.9 to 2.6 s. A signature
  edit's generation fell from 8 to 13 s to under 1 to 2 s: the C ABI names each type once a
  renaming round rather than on every lookup, and the bindings are generated at once
  ([results](/bench/generation/README.md#the-exports-generation)). What sets the time now:
  collecting the API, 2 to 7 s of the facade's compile on every edit, mostly the trait
  solver; the dev glue build, which recompiles
  moq-net and every moq crate above it, and writes a 312 to 417 MB `libmoq.a` and links a
  123 to 137 MB `libmoq.so` every time, both crate types and full debug info, of which a C
  caller links only the archive (one round built the archive alone in 9.0 CPU s, against
  12.6 for both, within the host's noise; line tables alone saved nothing); and the C
  caller's link of that archive, 1.7 to 3.6 s. In `ffi-release`, the glue's fat-LTO build,
  260 to 420 s an edit, sets the time. The check cannot share its compilation with the glue's
  build: it emits metadata alone, under the release profile, with `-Z` flags the leaf proofs
  need and only the exporter's nightly takes, while the glue builds code with the rustc cargo
  resolved, in the caller's profile. On a shared host, mbx's scheduler gates compiles on
  memory pressure for minutes, which is the host's, not the route's
  ([mbx-test-pool](/quest/m0/mbx-test-pool.md) tracks its whole-pool test reservations).
- **TypeScript**: the translator keeps body write facts across rounds and makes each
  written type's inline parts once per body. In the generation benchmark
  ([results](/bench/generation/README.md#rust2-tss-translation)), paired compiler replays
  saved about 8% CPU on the body and signature edits. Translation still sets the route's
  time, at 3.75 to 4.12 wall s in the sequential post-change run. The caller's type check
  and run together took about half a wall second. The split between rustc's analysis,
  lowering, and the translator's own `tsc` check has yet to be profiled after this change.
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

Decided 2026-12-01 (maintainer, /quest-run on
[#1149](https://github.com/kixel-ai/rust2/pull/1149#issuecomment-7301812935)):

- ✅ Land the FFI signature-edit gains now, and keep the API collection, dev build, link,
  release LTO, TypeScript, Lean, and proof levers here. Rejected: holding #1149 until another
  route gains too.
