# [XS] Emit portable source paths in the Lean census

## Goal

The exact same refusal census matches the checked-in fixture on Windows and Unix, including relative source paths and span coordinates.

## Plan

`driver/lean/src/emit.rs` renders spans with rustc’s diagnostic formatter. Emit source path components with `/` at the census boundary. Preserve the diagnostic text, positions, ordering and spelling of legitimate filename characters. Run the existing exact `refuses` comparison on both platforms.

## Closes

- [#1240](https://github.com/kixel-ai/rust2/issues/1240)
