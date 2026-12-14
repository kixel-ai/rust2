# [S] Cut repeated work in vango's build and graph tests

## Goal

Keep the Cargo comparisons and cache assertions in `just vango test` while reducing the work that makes six tests slow on shared Linux hosts.

## Plan

In [the script key PR](https://github.com/kixel-ai/rust2/pull/1785), nextest marked both Cargo graph comparisons and four build tests (cross compilation, driver reuse, abort tests and test binary sharing) SLOW at 30.6–41.9 seconds. All six passed. Each creates a workspace and runs Cargo and vango repeatedly.

Measure fixture setup, toolchain probes and builds separately. Remove repeated work where the measurements show it matters, preserving independent cache state and the current slow threshold. Compare before and after in the full suite.
