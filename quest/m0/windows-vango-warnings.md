# [S] Compile Vango's tests with warnings denied on Windows

## Goal

Run `just vango test` through mise on Windows. [The xtask port](https://github.com/kixel-ai/rust2/pull/1759) found two warnings that stop compilation in the unchanged Vango tests before nextest can run.

## Plan

Gate [clippy_driver_path](/vango/crates/vango/tests/build.rs) like its only caller, the Unix Clippy relocation test. Give [the hub flag test](/vango/crates/vangod/tests/remote.rs) a mutable builder only where Unix permissions are set, preserving the private directory mode. Exercise both platforms with warnings denied.

## Hosts

- windows
