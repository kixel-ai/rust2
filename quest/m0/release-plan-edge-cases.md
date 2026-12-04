# [S] Fix rust2-release plan merge commits, Kind::New gating, and moved-crate edge cases

## Goal

Fix five correctness bugs in `rust2-release plan` (`release/src/detect.rs` and `release/src/plan.rs`) so merge commits preserve changed file lists, brand-new crates (`Kind::New`) require a Release PR gate (`requires_gate = true`), parent `.gitignore` edits trigger `cargo package --list`, moved crates resolve pre-move inheritance and nested-member filtering at their old path, and `*.md` files compiled via `include_str!` are not silently ignored.

Non-goals: changing `rust2-release semver`, `bump`, or `publish` (in [PR #1323](https://github.com/kixel-ai/rust2/pull/1323) and [PR #1321](https://github.com/kixel-ai/rust2/pull/1321)).

## Plan

Culprit PR: [kixel-ai/rust2#1276](https://github.com/kixel-ai/rust2/pull/1276) (`rust2-release plan`).

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ fix these planner edge cases in `m0` before `rust2-release` rolls out across the fleet (rejected: deferring to `m1` or leaving `Kind::New` ungated).

- **Merge commits (`release/src/detect.rs`):** Pass `-m` (or `--first-parent` consistent with main-branch history) to `git log --no-renames --name-only` so merge commits resolving manifest/code conflicts or carrying `BREAKING CHANGE:` footers do not emit empty file lists.
- **Brand-new crates (`release/src/plan.rs`):** Include `Kind::New` in `Plan::requires_gate` so unpublished first releases never route into the ungated direct OIDC patch push (where crates.io Trusted Publishing fails and new crate names should be reviewed).
- **Parent `.gitignore` edits (`release/src/detect.rs`):** Check ancestor `.gitignore` files (up to repo root) when deciding `relist = true` so root `.gitignore` edits affecting packaged files run `cargo package --list`.
- **Moved-crate history (`release/src/detect.rs`):** Pass the crate's pre-move manifest/dir to `inherits_moved()` and filter `ours_in()` relative to the commit's crate directory (`at`), not only the current `krate.dir`.
- **Packaged Markdown files (`release/src/detect.rs`):** Stop blindly ignoring every `*.md` file (or keep only root/doc files like `README*`, `CHANGELOG*`, `MIGRATE*` excluded while counting `src/**/*.md` / included Markdown files as code changes).
- Add regression tests in `release/tests/plan.rs` covering each case.

## Related

- [rust2-release](/quest/m1/release/README.md) - workspace release epic building on `plan`
