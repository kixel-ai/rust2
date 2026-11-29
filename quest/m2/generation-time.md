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

- **FFI**, about 30 s in the dev profile, has no gain yet. Its stages are the export (a null
  one takes 9.6 s, 5.5 s of it writing every language's binding and the glue), the glue's
  build, which compiles the moq crates the export just checked a second time with other
  flags, and a 3.6 s link of the C caller against the dev `libmoq.a`. Prototype, in this
  order: skipping the bindings whose API and leaves are unchanged, keyed on the export's
  content, never on signatures alone, since a body edit can change a leaf; then sharing one
  compilation between the check and the build. Find why the first body edit's glue build took
  150 s on 40 CPU seconds in two runs while later ones took 8 to 13 s. Measure `ffi-release`.
- **TypeScript**: rust2-ts's own lowering, writing, and `tsc` check are about 4 s of the 5.5 s
  translation. Profile them on the body edit before choosing.
- **Lean**: `Rust.lean`, which no edit changes, is rechecked on every run for 2 to 4 s; the
  translation's 1.7 s is near the incremental check of moq-net.
- **Proof**: the benchmark checks each consumer's result against values worked out by hand,
  not against native Rust run on the edited source, and replays no edit in a dependency,
  which the reused output depends on (kio for Lean, which the pinned checkout takes from git,
  so it needs a path checkout). The replay of native outcomes `just driver lean-moq` adds is
  unmeasured.

## Waiting

- Maintainer: The drivers' gain needs incremental compilation of the edited crate, which the dotfiles' `build.incremental = false` turns off on our hosts so that mbx can cache every crate; with it off, a body edit's translation still takes about 10 s for TypeScript and 5 s for Lean, as before the change. Where should incremental compilation come from?
  - The translators set it (Recommended) - rust2-ts and rust2-lean pass `CARGO_INCREMENTAL=1` to their own check, which cargo applies to path crates alone, unless the caller set it; mbx then stops caching the moq crates in their target directory, which an edit recompiles anyway
  - The dotfiles drop the setting - every repository's edits gain, and mbx caches no path crate on any host
  - Leave it off - the gain stays on hosts with stock cargo only
