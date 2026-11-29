# [S] Sibling crates keep their spans under mbx's workspace-root remap

## Goal

An export whose workspace's sibling crates mbx compiles with `share_workspace_root` on, as on this repository's hosts and runners, records the same source spans in `api.json` as one without mbx.
`--baseline` then points at the definition behind a broken re-export, and a staged API merge keeps every location.

## Plan

Decided 2026-11-29 (maintainer, pick of [#1111](https://github.com/kixel-ai/rust2/pull/1111)): ✅ keep this quest (rejected: drop it).

Found by re-reviewing [#1043](https://github.com/kixel-ai/rust2/pull/1043) (Sol `xhigh`, [#1111](https://github.com/kixel-ai/rust2/pull/1111)): #1043 hands the workspace crates the export only compiles back to `RUSTC_WRAPPER` (`compile` in `ffi/src/driver.rs`), so mbx compiles them and remaps their workspace root.
The export reads their spans from metadata, where a remapped file has no local path, and `span::serialize` in `ffi/src/merge.rs` writes a span only from `RealFileName::local_path`, so each becomes `null`.

- Reproduce first: export a fixture whose facade re-exports a sibling crate's item under mbx with `share_workspace_root = true`, and compare its `api.json` spans with an export without mbx.
- Recommended: map mbx's remapped workspace root back to the real one when reading a span, which keeps the sibling crates cacheable across checkouts. The export never sees that prefix, since mbx adds it inside the wrapper, so this needs mbx's virtual root to be fixed or discoverable. Otherwise turn the remap off for those compilations, which keys each checkout's sibling crates apart and gives up part of the sharing #1043 added.

Public API: none; `api.json` spans fill in.
