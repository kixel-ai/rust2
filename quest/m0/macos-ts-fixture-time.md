# [M] Reduce macOS TypeScript fixture time for ends and ints

## Goal

Keep the language fixtures within nextest's existing slow limit under the macOS
merge gate. On mini, [the zlib PR](https://github.com/kixel-ai/rust2/pull/1784)
saw `lang::ends` take 68.918 s and `lang::ints` take 60.633 s during
`just ci` after [the fixture build changes](https://github.com/kixel-ai/rust2/pull/1823).
Both passed.

## Plan

Measure the complete `just ts test` run including prebuild, then compare the slow
fixtures in isolation to locate the cost. Preserve differential and snapshot
coverage and verify the improvement in the full run.

## Hosts

- macos
