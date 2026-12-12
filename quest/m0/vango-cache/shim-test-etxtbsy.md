# [XS] vango-shim tests write executables that a sibling test's fork can hold open

## Goal

`vango-shim`'s Linux tests pass under a runner that runs tests as threads of one process (`cargo test`, `vango test`), not only under nextest's process per test. `cargo_shim_copied_as_cargo_wraps_rustc` failed under `vango test` with `ETXTBSY` (`Text file busy`) running the shim it had just copied: another test's thread forked while `fs::copy` held the copy open for writing, so the child kept a write descriptor until it exec'd.

## Plan

- Create each executable the tests run (the copied shim and written scripts) where no fork in this process can inherit a write descriptor to it, such as a hard link to the built shim, or writing it from a child process, rather than retrying on `ETXTBSY`.
- Check with `bench/build/vango.sh rust2`, whose parity step runs these tests under `vango test` and `cargo test`.

Found in [PR #1658](https://github.com/kixel-ai/rust2/pull/1658).
