# [S] Export rust2-ffi through vango-shim with the same spans and cross-worktree hits

## Goal

`rust2-ffi` exports under `RUSTC_WRAPPER=vango-shim` write the same `api.json` and glue as an uncached export, and a second worktree's export hits the cache for every crate the exporter does not compile itself.

## Plan

Found exporting the `api` fixture from two copies of `ffi/fixtures` with a private `vangod` in the PR that forwarded rust2-ts's crates to the shim:
- Spans: under the shim, every object of the workspace's sibling members (`dep`, `tls`) has `span: null` in `api.json`, where the uncached export names `{"root": 0, "file": "dep/src/lib.rs", ...}`. The shim passes `--remap-path-prefix=<cwd>=.` to a workspace member it compiles (`Wrap::Workspace` hands those to `RUSTC_WRAPPER`), and the exporter resolves only mbx's `${workspace}` remap (see `remapped_spans` in `ffi/tests/fixtures.rs`). Teach the exporter's span resolution the shim's `.` remap, and extend `remapped_spans` with a wrapper that remaps as the shim does.
- Hits: the second worktree hit 31 of the first's 77 stored actions. Find which crates miss and why (per-crate `strace -e execve` of the exporter under the shim names them), and fix the key or the exporter's arguments that tie them to the worktree.
- Verification: the `api` fixture exported in two worktrees under the shim, byte-identical to an uncached export, with every forwarded crate hitting in the second.

## Related

- [Cut rust2 workflows over to vangod and vango-shim after fleet deployment](/quest/m0/vango-cache/rust2-cutover.md) - runs `rust2-ffi` fixtures on the shim
