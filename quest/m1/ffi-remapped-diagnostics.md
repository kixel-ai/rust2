# [S] Sibling crates' diagnostics show their source under mbx's workspace-root remap

## Goal

A refusal or baseline break the export reports at an item of a sibling crate mbx compiled with `share_workspace_root` on names the file by its path and shows its source, as it does without mbx.
The fixture tests then drop the `MBX_SHARE_WORKSPACE_ROOT=0` that `rust2_ffi()` in `ffi/tests/fixtures.rs` sets.

## Plan

Found while fixing `api.json` spans for the same remap: `span::local` in `ffi/src/merge.rs` maps mbx's `${workspace}` placeholder back to the workspace root when writing a span, but rustc renders a live span from a sibling's metadata by its remapped name, `${workspace}/...`, with no snippet, since the file has no local path.

- Reproduce first: export a fixture whose sibling crate holds an item the export refuses, under mbx with `share_workspace_root = true`, and compare the diagnostic with one without mbx.
- Likely fix: have the driver give the session a reverse mapping from `${workspace}` to the workspace root, so rustc loads the imported file's source as it does for rust-src, and confirm with the fixture tests run under mbx with the remap on.
