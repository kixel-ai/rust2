# [S] Keep repeated Lean comparisons working after mbx target pruning

## Goal

Repeated `lean-kio` and `lean-moq` comparisons in a warm checkout keep passing after mbx cache reclamation without leaving dangling nested target symlinks, preserving zero-mismatch Lean comparison output.

## Plan

`driver/lean/compare/kio.sh` and `driver/lean/compare/moq.sh` clone `kio` and `moq` under `driver/target/lean-{kio,moq}/` and invoke Cargo without `--target-dir`, creating nested mbx-managed `target` symlinks (`driver/target/lean-kio/kio/target` and `driver/target/lean-moq/moq/target`) inside the outer `driver/target` symlink. When mbx prunes checkout targets, those inner links can dangle while the outer `driver/target` stays live, causing Cargo to fail on the next `just ci` run with `File exists (os error 17)`.

Reproduce with managed cache reclamation between two runs, isolate which layer creates and prunes the inner links, and fix the target lifetime (such as an explicit live target directory outside the nested checkout or an mbx-owned repair path) without deleting a live cache target or the outer link. Verify two back-to-back runs with reclamation in between, plus an uncached control, produce identical Lean output.

## Closes

- [#1256](https://github.com/kixel-ai/rust2/issues/1256)
