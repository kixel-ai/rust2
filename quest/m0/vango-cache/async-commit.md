# [S] Commit vango-shim results off Cargo's critical path

## Goal

A cache miss in `vango-shim` returns to Cargo as soon as rustc exits, and the shim uploads its outputs after that, so a cold build through the shim takes no longer than one without it.

## Plan

Found in [kixel-ai/rust2#1605](https://github.com/kixel-ai/rust2/pull/1605). `bench/build/vango-shim.sh` on the `vango` workspace measured a cold build at 6.2 s wall and 4.2 s system CPU without the shim, and 7.9 s wall and 7.4 s system CPU through it. Each miss hashes its inputs and streams every output to `vangod` before the wrapper exits, while dependents wait on it.
- Hash and stage while rustc's dependents start: hand the daemon the output files (by descriptor on Unix, as restores already do) and let it hash and reflink them into the store. Or fork a detached uploader that holds its own hard links to the outputs, so later writes by Cargo cannot change what it uploads.
- Keep the commit atomic and the observed inputs exact. An upload that fails or finds a changed output commits nothing.
- Verification: rerun `bench/build/vango-shim.sh`, where cold through the shim is within noise of uncached, and the existing shim tests pass.
