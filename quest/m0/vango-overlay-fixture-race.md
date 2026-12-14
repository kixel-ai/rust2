# [XS] Isolate the Vango overlay tests' output directories

## Goal

The Rust 2015 and 2024 refusal tests for `cfg_macro` can compile concurrently without deleting each other's artifacts.

## Plan

During [PR 1716](https://github.com/kixel-ai/rust2/pull/1716)'s local CI, `edition_2015_is_refused` lost its object file while building `libcfg_macro-lib.rlib`. In `nightly/driver/vango/tests/overlay.rs`, both that test and `library_code_that_test_builds_change_is_refused` call `overlay_with` for the same fixture. Each call removes and recreates `cfg_macro-overlay` before compiling.

Include the edition in the output directory and verify that preparing one edition leaves the other's files intact. Keep both refusal checks running in parallel.
