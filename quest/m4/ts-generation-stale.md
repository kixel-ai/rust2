# [S] Verify the old TypeScript caller fails on the zigzag signature edit

## Goal

Make the [generation benchmark](/bench/generation/run.py) prove the old TypeScript call to `zigzag` has too few arguments when the signature changes. [Review of the C probe](https://github.com/kixel-ai/rust2/pull/1838) found that `Ts.stale` counts any nonzero `tsc` exit as success, including a missing import in the old caller.

## Plan

Check the unchanged caller before and after the edit outside timed stages. Require the argument-count diagnostic on the old call and verify an unrelated compiler failure stops the benchmark.
