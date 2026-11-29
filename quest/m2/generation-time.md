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
result. The drivers now keep the analyzed package's incremental state across edits, which
brought the Lean route from 11.6 s to 2.6 s and the TypeScript route from 9.7 s to 6.3 s
with incremental compilation on. What remains:

- **FFI**, about 30 s in the dev profile, has no gain yet. Its stages are the export (a null
  one takes 9.6 s, 5.5 s of it writing every language's binding and the glue), the glue's
  build, which compiles the moq crates the export just checked a second time with other
  flags, and a 3.6 s link of the C caller against the dev `libmoq.a`. Prototype, in this
  order: skipping the bindings whose API and leaves are unchanged, keyed on the export's
  content, never on signatures alone, since a body edit can change a leaf; then sharing one
  compilation between the check and the build. Measure `ffi-release` beside it.
- **TypeScript**: rust2-ts's own lowering, writing, and `tsc` check are about 4 s of the 5.5 s
  translation. Profile them on the body edit before choosing.
- **Lean**: 1.8 s of translation and 0.6 s checking `MoqNet.lean`; it is near its floor
  unless the check of moq-net itself shrinks.
- The replay of native outcomes `just driver lean-moq` adds is unmeasured.

## Waiting

- Maintainer: The drivers' gain needs incremental compilation of the edited crate, which the dotfiles' `build.incremental = false` turns off on our hosts so that mbx can cache every crate; without it a translator edit still takes 9.7 s (TypeScript) or 11.6 s (Lean). Where should incremental compilation come from?
  - The translators set it (Recommended) - rust2-ts and rust2-lean pass `CARGO_INCREMENTAL=1` to their own check, which cargo applies to path crates alone, unless the caller set it or `CI` is set; mbx then stops caching the moq crates in their target directory, which an edit recompiles anyway
  - The dotfiles drop the setting - every repository's edits gain, and mbx caches no path crate on any host
  - Leave it off - the gain stays on hosts with stock cargo only
