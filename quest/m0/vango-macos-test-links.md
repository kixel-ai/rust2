# [S] Exercise Vango's native test link path on macOS

## Goal

Make `test_targets_share_one_binary_unless_they_would_differ` in [build.rs](/vango/crates/vango/tests/build.rs) test the host's actual link strategy. [The xtask port](https://github.com/kixel-ai/rust2/pull/1759) reproduced the failure on its unchanged base on macOS. Rust rejects the announcer's ELF `.init_array` as an invalid Mach-O section.

## Plan

[Link selection](/vango/crates/vango/src/link.rs) captures test links only for Linux. Keep the Linux sharing and isolation assertions. Exercise separate native launches on macOS with a Mach-O constructor section for both the crate and test constructors, comparing the effects with Cargo as on Linux. Check both hosts, including a variant that fails to run a constructor.

## Hosts

- macos
