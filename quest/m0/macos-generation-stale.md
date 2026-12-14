# [S] Verify the generation benchmark rejects the old C signature on macOS

## Goal

Make the [generation benchmark](/bench/generation/run.py) prove the signature edit breaks the old caller. [The C fixture review](https://github.com/kixel-ai/rust2/pull/1829) found that `Ffi.stale` accepts any compiler failure. In the macOS dev shell its `cc -fsyntax-only -std=c11 -Werror` rejects Nix's unused library paths even on a valid call.

## Plan

Compile without linking and keep warnings fatal. Exercise the unchanged caller before and after the signature edit, checking that the rejection names the changed signature and an unrelated compiler failure fails the benchmark.

## Hosts

- macos
