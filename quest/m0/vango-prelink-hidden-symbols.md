# [M] Keep hidden native symbols reachable when Vango prelinks dependencies

## Goal

Vango links and runs the same programs as Cargo when a dependency bundles hidden native definitions that executable objects reference. A warm prelink decision remains safe after edits add such a reference.

## Plan

[The cold benchmark](https://github.com/kixel-ai/rust2/pull/1860) reproduced a failed `vangod` link on aarch64 Linux with rustc 1.98.1 and bundled LLD, with and without profiling. Use [the LLD flags](/bench/build/README.md#cold-test-builds-at-the-same-optimization-level) and `bench/build/vango.sh --cold-pairs 1 rust2`. The executable needs `ZSTD_endStream`, `ZSTD_compressStream` and `ZSTD_decompressStream`. Its `.vprelink` decision placed `zstd_sys` in the shared library. `readelf -Ws` shows a global hidden definition of `ZSTD_endStream` in the rlib, absent from the shared library's dynamic exports.

[The prelink proof](/vango/crates/vango/src/link/prelink.rs) checks the shared library against a stub executable. It misses references from the real executable to definitions the library cannot export. Exclude unsafe archives and their dependents before substitution, invalidate stale decisions and cover cold and warm links against Cargo with a small native fixture. Verify the original benchmark too.
