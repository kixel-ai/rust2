# [S] Restore the Windows driver suite

## Goal

The full Windows driver lane passes with the profile, dependency drop, inherited output and panic location cases still active.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Separate the four independent failures so each can land with its own Windows evidence. Keep the final check on their combined head.

After the children land, run `mise exec -- quest gate just driver test` under the normal schedule and confirm that `text_replays`, `dependency_drop`, `inherited_output` and `panic_paths` all ran. Compare the combined diagnostics and replay results with each focused fix. [The Windows Go link change](https://github.com/kixel-ai/rust2/pull/1956) exposed failures in unrelated driver fixtures.

## Hosts

- windows - exercise the native MSVC toolchain and test processes

## Closes

- [#1957](https://github.com/kixel-ai/rust2/issues/1957)
