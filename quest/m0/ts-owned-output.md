# [S] Confine TypeScript regeneration to translator-owned output

## Goal

Regeneration retires stale translated modules and maps while preserving unrelated files and files outside the output directory.

## Plan

`ts/src/program.rs` recognizes generated modules by header, maps by suffix, and directories via a query that follows links. Establish ownership for stale maps, validate write destinations before overwriting, and keep traversal and writes inside the output tree. Run ordinary successive translations over mixed output and verify the contents of unrelated files, including files behind linked entries.

## Closes

- [#1180](https://github.com/kixel-ai/rust2/issues/1180)
