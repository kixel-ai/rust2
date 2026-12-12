# [M] Cut rust2-release's per-plan git and cargo subprocess fan-out

## Goal

Measure and cut the `git` and `cargo` processes one `rust2-release plan` spawns, so the releaser runs faster on real workspaces and `just release test`'s stubbed lane drops further. After [PR #1621](https://github.com/kixel-ai/rust2/pull/1621) moved fixture setup into shared seeds, the 137 `rust2-release` invocations are about half of that lane's ~35 CPU-s (130-170 ms CPU each), and one stubbed `plan` of the four-crate `chain()` fixture spawns about 40 `git` processes plus several `cargo` and `rustc -vV` runs.

Non-goals: the rustdoc and `cargo-semver-checks` cost of real API checks (owned by [release-api-diff](/quest/m2/release-api-diff.md)), and changing what the plan reads or reports.

## Plan

- Profile one stubbed `plan` and one `bump` on `chain()` by subprocess (`strace -f -e trace=execve` via `nix shell nixpkgs#strace`) and by the releaser's own CPU, to tell spawn count from work done in-process in the unoptimized test build.
- Batch per-crate and per-commit `git` reads (such as `git cat-file --batch` for blobs and one `git log` or `rev-list` walk instead of per-path calls) where the profile shows repeated calls.
- Verify with same-host before/after CPU of the stubbed lane and of `just release test`, with identical test counts.

## Related

- [Embed cargo-semver-checks in-process in rust2-release](/quest/m2/release-api-diff.md) - the separate real-API cost
