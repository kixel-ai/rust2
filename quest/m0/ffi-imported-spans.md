# [M] Relocate imported spans across mbx target symlinks

## Goal

Generate identical FFI exports from checkouts of different depths while imported diagnostics still name the correct source and byte range.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Match the lexical and resolved roots first. Only after both miss, resolve the joined remapped path and retry root matching. File identity and an approved root remain mandatory.

Reproduce `export_is_relocatable` in `ffi/tests/fixtures.rs` with a real target symlink and nested workspace whose Cargo root is physical. Use [the isolated change](https://github.com/kixel-ai/rust2/commit/5963e37c68e31ea73536fa42b7658f625be33225) as evidence. In `nightly/extract/src/span.rs` keep root ordering, platform path normalization and the imported source hash check. Apply the second lookup to the joined path only on a miss. Do not accept an arbitrary canonical file or serialize the absolute checkout path.

Compare complete exports, relocated diagnostics and the direct path case. Include a same-length source change, a missing target and an out-of-root resolution. None may falsely map to local source.

## Closes

- [#1925](https://github.com/kixel-ai/rust2/issues/1925)
