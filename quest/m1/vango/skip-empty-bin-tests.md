# [S] Skip empty binary test targets in vango test

## Goal

`vango test` neither links nor runs a `[[bin]]` test target that defines no tests, while still printing Cargo's `running 0 tests` result lines for it so output stays identical to `cargo test`.

## Plan

Split from single-binary test linking in [PR #1662](https://github.com/kixel-ai/rust2/pull/1662). The original plan said to skip these targets, but that PR links them like any other test target. In a unified binary they add only their small objects plus one dispatch entry, so what's left to save is that small link work and one process launch each; they still compile, since detection reads their objects.

- Detect a zero-test target from its own captured objects, which hold no libtest test descriptors, rather than parsing source.
- Keep the target's launch-table entry, mark it as having nothing to run, and have the runner print the empty result in Cargo's order.

## Waiting

- Maintainer: is skipping empty `[[bin]]` test targets still worth doing now that unified binaries cut their link cost to a few objects?
  - Drop it (Recommended) - the saving is a few objects of link work and one tiny process per binary, and parity with Cargo's empty result lines adds runner special cases
  - Do it - most binaries in a workspace like `moq` have no tests, so skipping them trims `test-run` launches
