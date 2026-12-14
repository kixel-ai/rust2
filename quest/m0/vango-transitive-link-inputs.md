# [M] Invalidate every vango link when a transitive native archive changes

## Goal

A warm build and a daemon restore must run the same executable as a clean build after a change confined to a transitive native archive. Cover ordinary static links and prelinked executables, including separately linked tests.

## Plan

[Review of the prelink change](https://github.com/kixel-ai/rust2/pull/1730#issuecomment-7689557671) exposed a gap shared with main. In `exec.rs`, scheduling waits for the link closure but `compile` adds only direct dependencies' output digests to the final invocation key. A pipelined intermediate library can use unchanged metadata while the leaf's bundled native code changes. The executable can then pass its stamp or restore an old result before the linker runs.

- Include the content of the full linked archive closure in every final link key, preserving metadata-only pipelining and incremental seed reuse. Audit captured test links and unbundled native inputs too. Hashing only the prelink environment would miss static links.
- Add a build integration fixture with an executable calling through a middle crate into a leaf bundling a C archive. Change only the C function's return value from 1 to 2 at the same path. Assert the leaf archive changed while its metadata and the middle crate's outputs stayed identical.
- Run with static linking and with a prelink-eligible registry group on Linux/lld. Check the actual dynamic dependencies to prove both paths ran. Prime the daemon with 1, then test a warm stamp and a wiped target against that stale daemon independently. Compare output with a clean Cargo build of 2, verify the updated result restores, and check an unchanged rebuild stays fresh. Show the stale result on the old key first.
