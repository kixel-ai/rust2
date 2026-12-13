# [S] Exercise competing target directory renames deterministically

## Goal

Keep [the target directory race](/nightly/ts/src/browser.rs) covered on Windows without relying on 2,000 OS threads and spin delays. [The xtask port](https://github.com/kixel-ai/rust2/pull/1759) measured 55.928 seconds for `makes_the_target_dir_beside_cargo`.

## Plan

Coordinate real filesystem operations at directory creation and rename boundaries so each side wins in turn. Check that the visible directory is tagged, that losing creation cleans up, and that unrelated errors still propagate. Demonstrate the test catches publishing the directory before its tag and measure both Windows and Linux.

## Hosts

- windows
