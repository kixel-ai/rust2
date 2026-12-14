# [S] Cut repeated work in vango's build tests

## Goal

Keep the Cargo comparisons and cache assertions in `just vango test` while reducing the work that makes four build tests slow on shared Linux hosts.

## Plan

In [the script key PR](https://github.com/kixel-ai/rust2/pull/1785), nextest marked four tests in [build.rs](/vango/crates/vango/tests/build.rs) SLOW at 30.6–41.9 seconds. Cross compilation, driver reuse, abort tests and test binary sharing later hit the 60-second timeout in the full suite. All four passed in 14.5–24.9 seconds when run with just one other test.

Measure fixture setup, toolchain probes and builds separately. Remove repeated work where the measurements show it matters, preserving independent cache state and the current slow threshold. Compare before and after in the full suite.

## Related

- [Cargo graph comparisons](/quest/m0/vango-graph-test-time.md) owns the graph test work. The unit graph comparison also timed out on Linux and took 50.5 seconds in the smaller run.
