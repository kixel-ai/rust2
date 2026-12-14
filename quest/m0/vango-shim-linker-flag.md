# [S] Exercise linked objects with the host's Linux linker

## Goal

The shim's linked-object test passes on Linux with both GNU ld.bfd and lld while still detecting a changed object at the same path.

## Plan

In [PR #1792](https://github.com/kixel-ai/rust2/pull/1792), `just ci` on aarch64 Linux failed in [linked_object_keys_the_binary](/vango/crates/vango-shim/tests/shim.rs). It passes `-Wl,--threads=1` on every Linux target, but the dev shell's ld.bfd rejects that option. Exercise a linker flag both accept and retain the assertions about the link report, changed output and cache hits. Verify on both linkers.
