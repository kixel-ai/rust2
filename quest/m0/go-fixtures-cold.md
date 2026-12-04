# [S] Keep the Go fixtures inside their bound on a cold run

## Goal

`just go test`, and `just ci` when it selects go, passes on the first run from a fresh
checkout, without raising nextest's 60 s hang bound in `go/.config/nextest.toml`.
Non-goals: making each Go fixture faster.

## Plan

From a cold checkout, the first fixture's `rust2-go` builds std from source into the shared
`go/target/tmp/build` (about 46 s under load, and mbx doesn't cache it). The other fixtures
wait on that target directory's lock, so all of them pass the bound, and a second run passes.

Decided with the maintainer on 2026-12-04, in /quest-import:

- ✅ `just go test` builds the shared std into the fixtures' target directory, with the
  same toolchain, target and flags, before nextest starts, so no fixture's timer runs
  during the cold build (rejected: a per-binary override sized from a measured cold run,
  which delays catching a real hang and leaves the cold run slow).

Verify from a checkout with no `go/target/tmp/build`, all fixtures selected: record the
prewarm's time and the fixtures' times separately, and confirm a warm rerun pays nothing
for the prewarm.

## Closes

- [#1273](https://github.com/kixel-ai/rust2/issues/1273)
- [#1288](https://github.com/kixel-ai/rust2/issues/1288)

## Related

- [mbx-test-pool](https://github.com/kixel-ai/rust2/blob/cceac2122349c82cf04af3ff52ec8ebd6c8e7f42/quest/m0/mbx-test-pool.md) (deleted; now tracked by kixel-ai/dotfiles' reenable-test-pool quest) - host contention that lengthens the same runs
