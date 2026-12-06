# [S] Disambiguate bound type args and target-split deps in rust2-release

## Goal

Fix `rust2-release`'s public-dependency matcher to disambiguate same-named bound type arguments by `(defining_crate, module_path)` and distinguish unconditional vs target-split dependency requirements, closing both the missed breaking-change false negative and the removed-private-target false positive documented in `release/README.md:116-121`. Non-goal: implementing a full boolean `cfg-expr` overlap solver.

## Plan

- **Same-named bound arguments (`release/src/rustdoc.rs:541-578`):** `unordered()` calls `as_written()`, which strips `"id"` and keeps only the last path segment, colliding e.g. `Handle<inbound::Frame, http02::HeaderMap>` with `Handle<outbound::Frame, http02::HeaderMap>`. Resolve argument `id`s via `doc["paths"]` and `doc["external_crates"]` (already loaded in `exposed()` at lines 352-355) to `(defining_crate, module_path)` before hashing.
- **Target-split requirements (`release/src/api.rs:463-514`):** when `now.get(&key)` is `None`, `counterparts` currently unions all current declarations with the same `rename`. Replace that union fallback with explicit unconditional vs target-scoped matching:
  - A baseline unconditional `(r, None)` with no current `(r, None)` must be covered by each current `(r, Some(t))` individually (preventing Windows `>=1, <3` from masking Unix dropping `2.x`).
  - A baseline `(r, Some(t))` with no current `(r, Some(t))` falls back only to current `(r, None)` (preventing removing a private target declaration from falsely flagging a major break against another target).
- Update `release/README.md:116-121` to note only overlapping distinct `cfg` predicates remain out of scope, and add regression tests for both cases.

## Closes

- [#1352](https://github.com/kixel-ai/rust2/issues/1352)
