# [S] Freeze every version the release branch holds

## Goal

`just ci` refuses a change to a std package, `rust2-std`, or `kla` under a version `release`'s tip
already holds, on both `main`'s and `release`'s merge queues. So no PR can change what a
running or later publish ships under that version, and no check probes a registry to decide
what is released.

## Plan

[#1414](https://github.com/kixel-ai/rust2/issues/1414): with `std.yml` dispatched by hand, a PR
can land a change under a version a concurrent run is publishing. crates.io, npm, PyPI, and
Central fail the next run loudly, while C, the Dart and Go tags, and nuget.org silently keep the
old contents.

- `package.py std --check --release <ref>`, which `just ci` passes as `origin/release`, compares each package against that commit: when the
  candidate's version of a package equals the one `release` holds, its files, licenses, and
  metadata must match what `release`'s builder writes. It keeps refusing a version off the ABI's
  line and one older than `release`'s.
- `std.py` refuses a changed packaged `rust2-std` under the version `release` holds, and a
  changed `abi.txt` within the ABI number `release` holds. Its Rust API check (`api`) moves
  its baseline from crates.io's newest patch on the ABI line to the crate `release` holds.
- `just ci` stops asking registries and tags: `package.py std --check` drops its
  `std_released` calls, and `std.py`'s `just ci` mode drops its crates.io comparison, so the
  checks need no network beyond fetching `release`. The lookups `std.yml` and an export's tagged
  build make to decide whether a version is published (`std.py`'s `new`/`published`,
  `std_central`, `package.py std --published`) stay; delete whatever only `just ci` used. [#1415](https://github.com/kixel-ai/rust2/pull/1415)'s
  `@rust2/std` type check moves from the newest version npm holds on the ABI's line to
  `release`'s.
- `just ci` fetches `release` when the checkout lacks it, and fails if it can't, rather than
  treating every version as unreleased. A bare `--check`, as `std.yml`'s Go job runs on its own
  shallow checkout, keeps checking only the checked-out package, so rerunning an older cut still
  works.
- `kla` takes the same rule: its packaged files (`cargo package --list`) under the version
  `release` holds must match `release`'s.
- Once, in this PR, bump each package whose `main` contents differ from what its registry or tag
  serves under the same version, and each that `main` changed under the version `release` holds,
  so the git rule starts from what was really published. `kla` is one: [#1404](https://github.com/kixel-ai/rust2/pull/1404)
  changed its sources under the `0.3.0` [#1364](https://github.com/kixel-ai/rust2/pull/1364) published.
  ABI 2's new line, if it has landed, already covers the std packages.
- Update `ffi/release/README.md`'s std packages section, `std.yml`'s header, and `ffi/README.md`.

A PR in `main`'s queue that checked against an older `release` tip can still land a change
under a version a promotion just froze. The next promotion then fails `release`'s queue loudly,
and `main` bumps the version: loud, never silent, so no lock is added for it.

Tests: a change under a version `release` holds fails on a `main` candidate and on a `release`
candidate (a backport), the same change with a patch bump passes, a change under a version
`release` doesn't hold passes, and a missing `release` ref fails.

## Closes

- [#1414](https://github.com/kixel-ai/rust2/issues/1414)
