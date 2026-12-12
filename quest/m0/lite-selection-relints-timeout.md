# [S] Keep the rust2-lite selection test inside its bound in a full just ci

## Goal

`rust2-lite::lint selection_relints` passes within the driver lane's 60-second bound in a full `just ci`, as it does when the lane runs alone, so a diff that selects the driver module no longer fails the gate before `ffi` and `ts` run.

## Plan

Found by [#1639](https://github.com/kixel-ai/rust2/pull/1639): in two full `just ci` runs on its head (2026-12-12, a 32-core host at load 25-34), `selection_relints` timed out at 60 s while the lane's other lite tests each took 26-29 s and finished together; `just driver test` and `sh/dispatch.sh ci --only=driver` on the same head passed it in under a second.

- Find what the full run does before `test driver` (the `release` and `vango` lanes, or `check_lint`'s workspace-wide cargo calls) that makes the lite fixture's builds cold, given that `fresh` empties only each test's own target directory, and why the four other tests finish at the same moment, which suggests one shared wait.
- Fix that cause, so the five cold `rust2-lite` runs `selection_relints` makes share the warm builds the others get, rather than raising the bound.
- Reproduce with the full `just ci` before and after, and record both timings in the PR.
