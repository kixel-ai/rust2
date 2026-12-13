# [S] Consult the remote's input sets when no local one matches

## Goal

A daemon with a remote restores a path-keyed action for a second checkout even after it restored the same invocation for another checkout. Today `Request::Inputs` (`vango/crates/vango-cache/src/daemon.rs`) asks the remote for input sets only when the store has none for the invocation, so once one checkout's observation is local, another checkout whose recorded inputs differ (such as an `OUT_DIR` or build-script output naming its path) sees only the nonmatching local set and compiles what the remote holds.

Non-goals: changing which inputs key an action.

## Plan

✅ Decided 2026-12-13 (maintainer, /quest-run): make a second request for the remote's input sets when no local set matches, preserving zero-remote-round-trip warm hits, existing key semantics, and `RECENT_SETS`-bounded result sets (rejected: keeping local-only discovery, which forces a daemon serving multiple checkout paths to compile path-keyed actions locally).

- Let the client say no local set matched, and have the daemon then fetch the remote's sets, capped at `RECENT_SETS` together with the local ones, so a warm lookup still makes no remote request.
- Test two worktrees of the fixture's full workspace on one cold daemon with a remote, built one after the other: the second restores `sys` and `app` with nothing compiled.

Found in [PR #1725](https://github.com/kixel-ai/rust2/pull/1725).
