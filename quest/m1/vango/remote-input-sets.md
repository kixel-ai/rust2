# [S] Consult the remote's input sets when no local one matches

## Goal

A daemon with a remote restores a path-keyed action for a second checkout even after it restored the same invocation for another checkout. Today `Request::Inputs` (`vango/crates/vango-cache/src/daemon.rs`) asks the remote for input sets only when the store has none for the invocation, so once one checkout's observation is local, another checkout whose recorded inputs differ (such as an `OUT_DIR` or build-script output naming its path) sees only the nonmatching local set and compiles what the remote holds.

Non-goals: changing which inputs key an action.

## Plan

- Let the client say no local set matched, and have the daemon then fetch the remote's sets, capped at `RECENT_SETS` together with the local ones, so a warm lookup still makes no remote request.
- Test two worktrees of the fixture's full workspace on one cold daemon with a remote, built one after the other: the second restores `sys` and `app` with nothing compiled.

## Waiting

- Maintainer: should a lookup whose local input sets all mismatch make a second request for the remote's sets?
  - Second request on mismatch (Recommended) - restores path-keyed actions across checkouts and costs a remote round trip only on a local mismatch
  - Keep local-only discovery - no protocol change, but a daemon serving several checkout paths compiles their path-keyed actions locally

Found in [PR #1725](https://github.com/kixel-ai/rust2/pull/1725).
