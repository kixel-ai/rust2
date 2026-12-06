# [S] Avoid mbx scheduler starvation on rust2-ffi step::once

## Goal

Prevent `rust2-ffi`'s parallel `api_*` fixture tests from deadlocking `mbx` scheduler slots while blocked on `step::once`'s file lock, so `just ci` does not hit 600-second nextest timeouts under host load. Non-goal: disabling `mbx` test scheduling globally.

## Plan

Decided 2026-12-06 (maintainer, `/quest-import` on [#1446](https://github.com/kixel-ai/rust2/issues/1446)):

- ✅ Wait on upstream [jdx/mr-boxington#1107](https://github.com/jdx/mr-boxington/issues/1107) in `## Waiting` rather than landing a throwaway local pre-build workaround in `ffi/justfile` (rejected: adding a local pre-build workaround now and removing it later).

Verification notes once upstream lands:

- Confirm `mbx` ships the nested-compile admission fix from [jdx/mr-boxington#1107](https://github.com/jdx/mr-boxington/issues/1107) and hosts/flake update to it.
- Verify parallel `rust2-ffi::fixtures` `api_*` runs complete without starving `ffi_exports` under `mbx` `scheduler.tests = true` and `scheduler.pressure = true`.

## Waiting

- jdx/mr-boxington: [jdx/mr-boxington#1107](https://github.com/jdx/mr-boxington/issues/1107) fixes nested-compile scheduler admission so `api_*` tests waiting on `step::once` cannot starve the build holding the lock; check issue state and host `mbx` version, then verify under load.

## Closes

- [#1446](https://github.com/kixel-ai/rust2/issues/1446)
