# [M] Preserve archive dependencies in unified vango test links

## Goal

Build and run the pinned moq tests with vango on aarch64 Linux using the default GNU ld.bfd, with the same outcomes as Cargo.

## Plan

[Cold profiling](https://github.com/kixel-ai/rust2/pull/1810) found a failing unified link on aarch64 Linux with stock rustc 1.98.1. After `cargo fetch --locked`, reproduce with [the moq benchmark](/bench/build/vango.sh). Cargo links successfully. Both captured moq-relay link specs put reqwest before futures_channel. The unified command puts futures_channel first, then reqwest, which needs `futures_channel::mpsc::SenderTask::notify`. The earlier archive defines it (`nm -C`), but ld.bfd has already scanned it.

In [link.rs](/vango/crates/vango/src/link.rs), merging a member's rlibs advances the cursor past already seen archives without repairing an inverted pair. Preserve dependency order across the whole group. Cover a late member that adds a dependency between previously ordered archives and verify the link with a single-pass archive linker.
