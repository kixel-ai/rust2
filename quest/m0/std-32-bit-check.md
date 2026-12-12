# [S] Check rust2-std on a 32-bit target in the merge gate

## Goal

`just ci` compiles `rust2-std` for a 32-bit target whose `u64` aligns to 4 (`i686-unknown-linux-gnu`, or `i686-linux-android` as the nightly "API 24, 32-bit" job builds), so a layout assertion or `usize` assumption that breaks 32-bit builds fails the merge gate rather than the next nightly. [PR #1515](https://github.com/kixel-ai/rust2/pull/1515)'s `Ref` layout assert hard-coded 8-byte `u64` alignment and passed every merge check; only a review caught it, reproduced by `cargo check --target i686-linux-android` in `ffi/runtime/std` with the android shell's nightly.

## Plan

- Add the target to `rust-toolchain-stable.toml`'s `targets` (and `ffi/runtime/std/rust-toolchain.toml`'s), and a `cargo check --locked --target i686-unknown-linux-gnu` of `ffi/runtime/std` to the ffi checks `just ci` runs: a lib check needs no linker or sysroot beyond the target's std.
- Measure the added wall time and toolchain download on a warm cache before and after, and record both in the PR.

## Related

- [nightly-green](/quest/m0/nightly-green/README.md) - the nightly job that otherwise catches it first
