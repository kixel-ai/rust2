# [S] Pass the build-script shim's roots to its C-compile trampolines

## Goal

A build script that compiles C, prints no `rerun-if-changed` line, and lives in a workspace (not under Cargo's home) hits across linked git worktrees. Today the C-compiler trampoline (`vango-shim` `cc.rs`) builds its own `native::Action`, which probes ancestors for `Cargo.lock` and `.git` and reads a linked worktree's `.git` file inside the script's trace. That file's content (`gitdir: <main>/.git/worktrees/<name>`) differs in every linked worktree, so the traced key never matches across them, and it also misses whenever `Cargo.lock` differs. Outputs stay correct; only hits are lost.

## Plan

- The script shim passes the roots it computed (`target`, `cwd`, `workspace`, `worktree`, `gitdir`, `cargo`) to its descendants in an environment variable beside `cc::REPORT`, and the cc trampoline builds its `Action` from them instead of probing the filesystem.
- Test: a workspace crate whose `build.rs` runs a C compile and prints no `rerun-if-changed` hits from a second linked `git worktree` (found by reviewer on [kixel-ai/rust2#1698](https://github.com/kixel-ai/rust2/pull/1698)).

## Hosts

- linux - only Linux traces build-script runs
