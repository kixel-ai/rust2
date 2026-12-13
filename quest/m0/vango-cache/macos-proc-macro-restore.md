# [M] Restore the proc macro and its consumer from Vango's remote on macOS

## Goal

Make the second daemon in [the cold daemon test](/vango/crates/vango/tests/build.rs) restore the complete relocatable graph. [The xtask port](https://github.com/kixel-ai/rust2/pull/1759) reproduced the same result on its unchanged base on macOS. Of 20 actions, the peer restored 18 and reran the `macros` library and its `expand` test.

## Plan

Trace the producer and peer keys and upload and restore decisions for the proc macro first, including Mach-O linker inputs and checkout paths. Fix the first divergence without sharing path-sensitive outputs across checkouts. Keep both simultaneous builds and the exact counts. Compare the restored test with a clean build.

## Hosts

- macos
