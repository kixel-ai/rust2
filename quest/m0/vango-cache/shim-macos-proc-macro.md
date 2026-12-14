# [S] Keep restored Cargo proc macro install names independent of the producing checkout

## Goal

A macOS Cargo build through vango-shim that restores a proc macro from another worktree must not inherit the producer's absolute dylib ID. [The Vango fix](https://github.com/kixel-ai/rust2/pull/1835) reproduced a local shim hit across two identical Cargo projects with incremental off. `otool -D` on the second dylib still named the first target directory.

## Plan

The shim's ld64 trampoline strips debug map prefixes but leaves the default install name. Give proc macros a relocatable ID before signing, respect explicit install names, and separate the new key from existing results. Test a cross-worktree hit and run the consumer after removing the producer.

## Hosts

- macos
