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
- **Collection.** Collection keeps the trait solver's answers across its 9 passes and
  builds the future types it compares signatures to once. Its first pass takes 1.5 s,
  about 1.2 s of it first answers to some 13,100 mostly distinct trait questions. Each
  later pass takes about 0.16 s. Six of them only walk a few more types a signature named,
  so folding those types into the running pass could save about 1 CPU s, while keeping
  the order the export lists them in. Not pursued, per the 2026-12-05 decision below.
  [Collection's passes](/bench/generation/README.md#collections-passes-and-what-a-no-change-export-spends)
- **Cargo and mbx.** In an export with every dependency fresh, cargo took about 1.5 CPU s
  and mbx about 1.1, as much as collection. Not pursued, per the 2026-12-05 decision below.
- **Stale metadata.** Settled in [#1334](https://github.com/kixel-ai/rust2/pull/1334):
  only the late check stays, as an early one saves at most the stale first compile, 2.3
  to 4.9 CPU s of a 31 to 35 s export after a comment-only edit.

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
  Superseded in [#1334](https://github.com/kixel-ai/rust2/pull/1334), below.
- Decided with the maintainer on 2026-12-04: keep only the late stale-metadata check, and keep
  this quest open for collection's remaining passes, with Dev C waiting on upstream.
  [Decision](https://github.com/kixel-ai/rust2/pull/1334#issuecomment-7418104798)
- Decided with the maintainer on 2026-12-05, in /quest-run: ✅ park this quest until
  rust-lang/rust#151265 ships, after landing collection's shared future types, since what
  remains here saves at most about 1 CPU s of a 30 s edit (rejected: folding reached types
  into the running pass; looking into cargo's and mbx's overhead; deleting the quest).
  [Decision](https://github.com/kixel-ai/rust2/pull/1373#issuecomment-7440238736)

## Waiting

- rust-lang/rust: [rust-lang/rust#151265](https://github.com/rust-lang/rust/issues/151265)
  (Relink, Don't Rebuild) lets a body edit leave the crates above it relinked instead of
  recompiled. Resume Dev C once it ships in the nightly `rust-toolchain.toml` pins; check
  the issue's state and the nightly that carries its fix. [Relink](/quest/m3/relink.md)
  found that every edit to an `async fn` body still changed the hash an early cutoff
  keys on, and moq-net is mostly async, so measure a moq-net body edit before resuming.

## Closes

- [#1296](https://github.com/kixel-ai/rust2/issues/1296)

## Related

- [Relink](/quest/m3/relink.md) - tracks the same upstream lever for the build-speed benchmark
- [vango](/quest/m1/vango/README.md) - addresses warm edit build and relink latency without waiting on upstream `rustc`
