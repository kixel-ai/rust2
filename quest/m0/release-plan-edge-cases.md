# [S] Fix rust2-release plan merge commits, Kind::New gating, and moved-crate edge cases

## Goal

Fix five correctness bugs in `rust2-release plan` (`release/src/detect.rs` and `release/src/plan.rs`) so merge commits are diffed against their first parent while full topic-branch history is still traversed (`--diff-merges=first-parent`), brand-new crates (`Kind::New`) require a gated bootstrap Release PR (`requires_gate = true`) before OIDC publishing, parent `.gitignore` edits trigger `cargo package --list`, moved crates resolve pre-move inheritance and nested-member filtering at their old path, and Markdown files stay excluded as doc-only unless they serve as compiled inputs (`include_str!`/`include_bytes!`).

Non-goals: changing `rust2-release semver`, `bump`, or `publish` (in [PR #1323](https://github.com/kixel-ai/rust2/pull/1323) and [PR #1321](https://github.com/kixel-ai/rust2/pull/1321)).

## Plan

Culprit PR: [kixel-ai/rust2#1276](https://github.com/kixel-ai/rust2/pull/1276) (`rust2-release plan`).

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ fix these planner edge cases in `m0` before `rust2-release` rolls out across the fleet (rejected: deferring to `m1` or leaving `Kind::New` ungated).

- **Merge commits (`release/src/detect.rs`):** Walk the full history without a crate pathspec using `git log --diff-merges=first-parent --no-renames --name-only -z <base>..HEAD` (without `--first-parent` traversal and without plain `-m`), reading NUL-delimited path bytes and filtering unrelated directories before UTF-8 decoding relevant crate paths so non-UTF-8 filenames outside the workspace never abort planning. Avoiding the `git log` pathspec prevents Git's default history simplification from omitting a promotion merge carrying `BREAKING CHANGE:` when files came unchanged from the topic parent, while still traversing all topic-branch commits and emitting one record per SHA. Test a breaking topic commit behind a promotion merge, a breaking promotion merge taking files unchanged from the topic parent, a breaking promotion merge touching crate A while crate B diverged on `stable`, and a commit adding a non-UTF-8 filename outside the workspace.
- **Brand-new crates (`release/src/plan.rs`):** Include `Kind::New` in `Plan::requires_gate` so unpublished first releases never route into the ungated direct OIDC patch push. Update `Plan::summary` (`plan.rs`), `release/README.md`, and `quest/m1/release/stable-flow.md` (once [PR #1321](https://github.com/kixel-ai/rust2/pull/1321) and [PR #1323](https://github.com/kixel-ai/rust2/pull/1323) settle it) so approved `Kind::New` Release PRs route new crate names through an explicit first-publish bootstrap step (`publish-new` token + Trusted Publishing registration) before resuming OIDC publishing.
- **Parent `.gitignore` edits (`release/src/detect.rs`):** Check ancestor `.gitignore` files (up to repo root) when deciding `relist = true` so root `.gitignore` edits affecting packaged files run `cargo package --list`.
- **Moved-crate history (`release/src/detect.rs`):** Pass the crate's pre-move manifest/dir to `inherits_moved()` and filter `ours_in()` relative to the commit's crate directory (`at`), not only the current `krate.dir`.
- **Compiled Markdown inputs (`release/src/detect.rs`):** Preserve the documentation-only exclusion (so edits to `README.md`, `docs/guide.md`, or rustdoc includes like `#![doc = include_str!("../README.md")]` stay release-free) and count a packaged Markdown file only when it serves as a compiled runtime data input (distinguishing doc-attribute includes from non-doc `include_str!`/`include_bytes!` data includes, and covering both cases in `release/tests/plan.rs`).
- Add regression tests in `release/tests/plan.rs` covering each case.

## Related

- [rust2-release](/quest/m1/release/README.md) - workspace release epic building on `plan`
