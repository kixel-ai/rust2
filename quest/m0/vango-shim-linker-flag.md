# [S] Run the linked-object cache test with GNU ld and LLD

## Goal

Keep `linked_object_keys_the_binary` checking object changes and cache restoration
with the default Linux linker on both aarch64 and x86_64.

## Plan

[The flate PR](https://github.com/kixel-ai/rust2/pull/1772) hit GNU ld.bfd 2.46
rejecting `--threads=1` in [the shim fixture](/vango/crates/vango-shim/tests/shim.rs)
on aarch64 Linux. The unchanged test passed with the toolchain's LLD. Use a flag
both linkers understand for the extra argument in the cache key. Verify both with
`just vango test --test shim -- --exact linked_object_keys_the_binary`.
