# [S] Keep vango-shim's background uploads from failing when Cargo touches an output

## Goal

A compile result `vango-shim` uploads after returning to Cargo is stored even when Cargo touches the output's metadata meanwhile, so `rustdoc_json_restores_in_another_worktree` (`vango/crates/vango-shim/tests/shim.rs`) passes every run. On `main` it fails about one run in three: the first `cargo doc` stores two of the three metadata compiles it should.

## Plan

Found in [kixel-ai/rust2#1661](https://github.com/kixel-ai/rust2/pull/1661) while merging main; caused by [kixel-ai/rust2#1650](https://github.com/kixel-ai/rust2/pull/1650), which uploads after returning to Cargo.
- Evidence: the failing runs log `not caching dep-<hash>: invalid cache request: output changed during upload` from `vango-cache`'s client (`upload` in `vango/crates/vango-cache/src/client.rs` compares the file's length and mtime after streaming it). The upload runs after the shim returned ([kixel-ai/rust2#1650](https://github.com/kixel-ai/rust2/pull/1650)), and the file is the dependency's `.rmeta` that `cargo doc` then reads for rustdoc ([kixel-ai/rust2#1660](https://github.com/kixel-ai/rust2/pull/1660)).
- Repro: `for i in $(seq 10); do quest gate cargo nextest run -p vango-shim --test shim; done` from `vango/`.
- Find what changes the `.rmeta`'s mtime after rustc exits (Cargo or rustdoc), then fix it at the root: when only the timestamp moves, check the upload against the content's digest instead of the mtime, or upload from a snapshot the shim takes before it detaches. Keep refusing a result whose bytes changed.

