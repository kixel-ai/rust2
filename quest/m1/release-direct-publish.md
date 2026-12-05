# [M] Publish every bump directly, and plan an unmerged promotion

## Goal

`rust2-release run` publishes every bump, breaking ones and first releases included, by its
direct push to the release branch, with no Release PR, and `rust2-release plan --json` plans an
unmerged promotion candidate (`main` trial-merged into the release branch), reporting each
crate's next version and whether it breaks, so Kixel Quest renders the Promotion PR's preview and
migration notes before the merge.

## Plan

[#1346](https://github.com/kixel-ai/rust2/issues/1346): Kixel Quest's shared contract
([kixel-ai/quest#1376](https://github.com/kixel-ai/quest/pull/1376)) makes the maintainer's
promotion merge the only human gate, since it already chose any breaking change. Kixel Quest's
adoption of `rust2-release` ([its quest](https://github.com/kixel-ai/quest/blob/main/quest/m1/rust2-stable-releases.md))
waits on this.

Decided 2026-12-05 (agent, maintainer-authorized `/quest-plan` of release cutting), superseding
the 2026-12-02 gating decision in [rust2-release](/quest/m1/release/README.md)'s history:

- ✅ Follow the shared contract: every bump publishes by the direct push (rejected: keeping the
  gated Release PR for minor, major, and first releases, which the fleet's workflow no longer
  opens).

Guidance:

- Delete `run`'s gated path: the `rust2-release/<branch>` branch, the Release PR, and the `gated`
  record field with its merged-PR trust rule. Every batch is a single-parent bot commit whose
  first parent is its `base_sha`, pushed directly, and finished in step 1 if a run stops midway.
- A first release (`new`) takes the same push, then uploads with the `publish-new` token and
  registers its trusted publisher, which step 1 already finishes.
- `plan --candidate <rev>` plans a synthetic merge commit (`git merge-tree --write-tree` for the
  tree, `git commit-tree` with the release branch and `<rev>` as parents) in a scratch worktree,
  so the history scan sees `main`'s `!:` commits, failing on a conflict; `--json` adds each crate's `breaking` flag. Planning
  writes nothing, as now.
- Update `release/README.md` (`run`, `plan --json`), naming the release branch as the fleet does
  (`release` today) rather than `stable` in its prose and workflow example.

Tests: a breaking bump and a first release each push and publish with no PR, a rerun finishes a
batch whose push landed and whose publish failed, and `plan --candidate` reports a breaking bump
for a `main` that removed a public item and fails on a conflicting candidate.

## Closes

- [#1346](https://github.com/kixel-ai/rust2/issues/1346)
