# [S] Disambiguate bound type args and target-split deps in rust2-release

## Goal

Fix `rust2-release`'s public-dependency matcher to disambiguate same-named bound type arguments by `(defining_crate, module_path)` and distinguish unconditional-to-target splits from target moves, closing both missed breaking-change false negatives documented in `release/README.md:116-121` (and the removed-private-target false positive when an unconditional declaration remains). Non-goal: implementing a full boolean `cfg-expr` overlap solver.

## Plan

- **Same-named bound arguments (`release/src/rustdoc.rs:541-578`):** `unordered()` calls `as_written()`, which strips `"id"` and keeps only the last path segment, colliding e.g. `Handle<inbound::Frame, http02::HeaderMap>` with `Handle<outbound::Frame, http02::HeaderMap>`. Resolve argument `id`s via `doc["paths"]` and `doc["external_crates"]` (already loaded in `exposed()` at lines 352-355) to `(defining_crate, module_path)` before hashing.
- **Target-split requirements (`release/src/api.rs:463-514`):** when `now.get(&key)` is `None`, `counterparts` currently unions all current declarations with the same `rename`. Keep the union fallback for target-to-target moves documented in `release/README.md:112`, while tightening unconditional splits:
  - A baseline unconditional `(r, None)` with no current `(r, None)` must be covered by each current `(r, Some(t))` individually (preventing Windows `>=1, <3` from masking Unix dropping `2.x`).
  - A baseline `(r, Some(t))` with no current `(r, Some(t))` compares against current `(r, None)` if present; otherwise it keeps union coverage across remaining `(r, Some(t'))` declarations of the same rename (skipping only when the rename is gone entirely, so moving `cfg(unix)` to `cfg(any(unix, wasi))` while an unrelated Windows pin stays narrower does not falsely report a break, and moving `cfg(unix)` to `cfg(any(unix, windows))` with a narrower range is still caught; removing a private target declaration while another target declaration remains is an explicit trade-off absent `cfg` disjointness solving).
- Update `release/README.md:116-121` to match the tightened behavior, and add regression tests covering same-named bound args, unconditional-to-target split, and moving between target tables.

## Closes

- [#1352](https://github.com/kixel-ai/rust2/issues/1352)
