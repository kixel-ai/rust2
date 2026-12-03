# [S] Verify hosted Nix substitution and measure CI savings

## Goal

Demonstrate that fresh hosted runners restore the locked MIR sysroot and Hermes from the signed Kixel cache on both Linux architectures. Report how much wall time and runner CPU time the cache saves for Nightly, Valgrind, and Check.

## Plan

- After the first successful protected-main cache publication for both architectures, record its run URL and commit. On fresh x86_64-linux and aarch64-linux runners at that commit, capture the Nix log showing each exact output path copied from the cache with signature checking enabled.
- Compare cold and warm runs of each workflow at the same commit, runner image, architecture, and command. Change only access to the Kixel cache. Include a Nightly job that requests Hermes and count CPU time spent by the Nix daemon and its builders.
- Record the substitution logs, job links, cold and warm timings, and per-workflow deltas in the [measurement issue](https://github.com/kixel-ai/rust2/issues/1254), including any misses or regressions.

## Closes

- [#1205](https://github.com/kixel-ai/rust2/issues/1205)
- [#1254](https://github.com/kixel-ai/rust2/issues/1254)
