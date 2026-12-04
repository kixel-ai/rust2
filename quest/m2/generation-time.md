# [L] Shorten the dev C edit time

## Goal

Shorten the time from a Rust edit to a working C caller of a dev build, under
the [performance plan](/quest/README.md#plan), aiming for 100× or a worthwhile
gain with the remaining bottleneck measured.

## Plan

- **Dev C.** Once mbx gives moq's crates their own incremental state, a body
  edit took 11 to 21 CPU s to export and 11 to 24 to build the glue, each
  recompiling moq-net and every crate above it, since a body edit changes
  moq-net's metadata. The glue's recompiles wait on rustc relinking instead
  ([rust-lang/rust#151265](https://github.com/rust-lang/rust/issues/151265)).
  [Steady-state timings](/bench/generation/README.md#incremental-checks-under-mbx-and-the-release-glue)
- **Collection.** Of a 10.9 CPU s export, collection took 3.8 s over 9 passes
  that each start from nothing; after the first's 1.4 s, each repeats 0.25 to
  0.37 s of inferring instances and defining types to reach a few more types or
  leave out an orphan object. Carry the walk's reach, inferred instances and the
  trait solver's answers across passes, or fold newly reached types into the
  running pass, then measure against `--verify`'s clean exports. Most of the rest
  is checking moq-net and the crates above it.
  [Collection profile](/bench/generation/README.md#the-exports-collection)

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

## Closes

- [#1296](https://github.com/kixel-ai/rust2/issues/1296)
