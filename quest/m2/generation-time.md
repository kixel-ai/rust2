# [L] Shorten the dev C edit time

## Goal

Shorten the time from a Rust edit to a working C caller of a dev build, under
the [performance plan](/quest/README.md#plan), aiming for 100× or a worthwhile
gain with the remaining bottleneck measured.

## Plan

- **Dev C.** With mbx's learned incremental compiles on, a body edit took about
  14 CPU s to export and 15 to build the glue. Both recompile moq-net and every
  crate above it, since every source edit changes moq-net's SVH
  ([rust-lang/rust#151265](https://github.com/rust-lang/rust/issues/151265)).
  In one glue build of 24.4 CPU s, the glue crate itself took 8.0 s of rustc's
  fixed costs and those recompiles the rest.
  [Timings](/bench/generation/README.md#collections-trait-answers-and-what-an-edit-still-recompiles)
- **Collection.** Collection keeps the trait solver's answers across its 9
  passes and takes 3.35 to 3.7 s of a 5.9 CPU s export: 1.5 s in the first
  pass, then about 0.24 s in each later one, re-inferring instances and
  defining types to reach a few more types or leave out an orphan object.
  Carry the inferred instances across passes, or fold newly reached types into
  the running pass, then measure against `--verify`'s clean exports.
  [Collection profile](/bench/generation/README.md#the-exports-collection)
- **Stale metadata.** Detecting stale metadata before the session loads can
  save at most the stale first compile: 2.3 to 4.9 CPU s of a 31 to 35 s export
  after a comment-only edit. Rustc discards the whole session either way, and
  an incremental retry changes the metadata's SVH. The maintainer's choice is
  pending in [#1334](https://github.com/kixel-ai/rust2/pull/1334).

Use the [generation benchmark](/bench/generation/README.md) to compare warm
output with clean output and each edited caller's result with native Rust.

Decisions that constrain the remaining work:

- The Lean and TypeScript drivers enable incremental compilation for their own
  checks unless the caller specifies otherwise. This leaves the host's Cargo
  settings in place. [Driver decision](https://github.com/kixel-ai/rust2/pull/1109)
- The export check emits metadata with the flags its leaf proofs need. The glue
  produces code with the consumer's profile. Keep their builds separate and
  preserve the proofs in dev exports.
  [Build decision](https://github.com/kixel-ai/rust2/pull/1125#issuecomment-7264647067)
- The maintainer kept API collection and dev glue compilation open after the
  FFI signature-edit gains landed.
  [FFI decision](https://github.com/kixel-ai/rust2/pull/1149#issuecomment-7301812935)
- Land the measured Lean and C improvements while this quest tracks the default
  mbx metadata failure. Strict verification still covers every exported byte.
  [Scope decision](https://github.com/kixel-ai/rust2/pull/1244#issuecomment-7354558917)
- Decided with the maintainer on 2026-12-04, in /quest-import: ✅ detecting stale
  incremental metadata before the session loads, instead of
  [#1274](https://github.com/kixel-ai/rust2/pull/1274)'s check after analysis that then
  recompiles (about 17 CPU s per comment-only edit on the moq stand-in), is a Dev C lever
  here. Keep it only if it selects and invalidates the same prior session rustc would pick,
  safe against concurrent builds; the late check stays as the fallback. Verify byte-identical
  warm and cold metadata for comment edits and new modules (rejected: its own quest;
  keeping only the late check).
  Reopened with measurements in [#1334](https://github.com/kixel-ai/rust2/pull/1334); see
  the Plan's stale metadata.

## Closes

- [#1296](https://github.com/kixel-ai/rust2/issues/1296)
