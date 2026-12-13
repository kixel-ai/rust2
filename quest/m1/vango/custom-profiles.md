# [XS] Expose --profile in vango CLI

## Goal

Add `--profile <name>` to `vango build`, `vango check`, `vango test`, and `vango units` so workspaces using custom Cargo profiles (such as `rind`'s `test-fast`) build and cache directly under `vango` instead of only supporting `--release`.

Non-goals: changing Cargo profile resolution semantics already implemented in `vango/crates/vango/src/profile.rs`, or adding multi-profile matrix planning in one command.

## Plan

`vango/crates/vango/src/profile.rs:156-202` already resolves arbitrary `[profile.<name>]` tables, `inherits` chains, and output directory names (`Profiles::dir_name`), while `vango/crates/vango/src/main.rs:88-123` only exposes `--release`.

- Add `--profile <name>` to `Common` in `vango/crates/vango/src/main.rs` with `conflicts_with = "release"` (matching Cargo's refusal of `--release --profile ...`), and apply Cargo's own profile-name validation (allowed characters and reserved names such as `tmp`) so custom profile output directories match Cargo and never collide with `vango`'s root directories (`tmp`, `.explain`).
- Thread the requested profile name through `unit::Options` and `unit::build` (keeping `dev` / `test` / `release` defaults when omitted, and honoring `profile.release` for `--release`-style checks such as refusing `clippy-driver` on profiles that inherit from `release`).
- Verify `vango units` matches `cargo ... --unit-graph` for a custom `inherits = "dev"` profile (such as `test-fast`) and a custom `inherits = "release"` profile, and confirm cache keys and output directories (`target/vango/<profile>`) stay isolated from `debug` and `release`.

## Related

- [Add rind and local moq.pro corpora to vango build benchmarks](/quest/m1/vango/bench-consumer-corpora.md) - runs `rind` under `--profile test-fast`
