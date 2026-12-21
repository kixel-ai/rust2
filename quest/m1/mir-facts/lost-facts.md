# [M] Fail an export that loses a proven fact

## Goal

When the committed `api.json` proves a fact about an item and a new export of it does not, `rust2-ffi` fails at the item's span. The error names the fact, which bindings get slower, and the chain of calls to what broke the proof. Committing the new `api.json` accepts the loss, as it does an API break.

Non-goals: comparing timings, and reporting facts gained.

## Plan

Decided 2026-12-21 (maintainer, `/quest-plan`): ✅ fail until accepted (rejected: report only, which agents and CI miss).

Today nothing notices: `merge::bare_function` clears the facts before the lock compares functions (`ffi/ir/src/merge.rs:207`), although `api.json` stores them.

- Compare `no_block`, `no_foreign_callback`, `trivial_drop`, `leaf_eq`, `leaf_hash`, the allocator fact, and `leaf` unless [python-gil](/quest/m1/mir-facts/python-gil.md) has deleted it, in `ffi/cli/src/lock.rs`, apart from structural breaks. Say that callers still compile, so nobody reads a lost fact as a semver break.
- Compare facts only with the committed file the export finds by itself, never with one given as `--baseline`. The release workflow passes the last compatible release's there (`.github/workflows/bindings.yml:424`), so a loss already accepted would block the next patch release.
- Compare only targets both sides serve, under the same checked profile. Facts merge with AND across targets (`ffi/ir/src/merge.rs:689`), so name the target that lost one.
- An item that also breaks structurally reports only the break.
- Record the first cause of each failed proof in `leaf.rs`'s memo (its span and kind: assertion, loop, recursion, lock or other foreign call, indirect call, static, missing MIR) and rebuild the chain from it. Send causes to the CLI over the callback, never in `api.json`, which must not change when only a body's position does.
- A compiler bump can lose facts with no source change. The same error then points into std, and the bump's PR accepts it.
- Document the behavior beside the other breaks in `ffi/README.md`, including that a committed `api.json` must be refreshed for a gained fact to be protected.
- Verify with an exported crate edited each way: a getter that starts to lock, loop, panic, or call through `dyn`, and a new global allocator, each checked for its span and chain. An unchanged body, a moved body, a gained fact, and an accepted loss against an older `--baseline` must pass.

## Related

- [Python keeps the GIL on every call proven not to block](/quest/m1/mir-facts/python-gil.md) - widens what a lost fact costs
