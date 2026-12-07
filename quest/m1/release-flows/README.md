# Separate rust2-release into fix, additive, and breaking PR flows

## Goal

Extend [rust2-release](/release/README.md) to separate workspace releases into three per-crate flows (`fix`, `additive`, and `breaking`, plus gated `new` first releases) landed via regular PRs through full release CI / merge queue (auto-merged for eligible `fix` crates; manual-merge per independent `additive`, `breaking`, or `new` unit, supporting both squash and merge-commit queues), with optional per-crate policy ceilings enforced in PR CI so pure bugfixes ship automatically without waiting on unrelated API additions or breaking changes and one breaking crate never stalls the monorepo.

Non-goals: rewriting git history or cherry-picking individual commits within a single crate that mixes fix and breaking commits on one branch, forking `cargo-semver-checks`, hardcoding a branch workflow (`main` vs `stable`), or writing workflow PRs in sibling repositories (`kixel-ai/quest` and `moq-dev/moq` adoption is tracked via their open issues).

## Plan

Supersedes the 2026-12-05 all-direct release push model in `release/src/run.rs` (where every planned bump pushed directly via a GitHub App ruleset bypass and bundled unrelated crates into one batch). The tool stays branch-agnostic and operates on whichever release branch is checked out.

## Related

- [Watch upstream cargo-semver-checks for new minor lints](/quest/m3/semver-checks-watch.md) - quarterly check to adopt new upstream additive lints and retire redundant local checks
