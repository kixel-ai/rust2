# vango-cache: Rust build cache replacing mbx

## Goal

Build and ship our own Rust build cache under `vango/` (`vango-cache` library crate, `vangod` persistent local/remote CAS daemon, and `vango-shim` drop-in Cargo/rustc/cc wrapper, sharing one store with [vango](/quest/m1/vango/README.md)'s DAG and test cache) to replace `mbx` and `mbx-cache` across our Linux, macOS, Windows, Nix, and CI fleet, eliminating flag-allowlist bypasses, broken-blob 404 evictions, 30 GiB server RSS, and cross-worktree incremental misses.

Non-goals: maintaining wire or storage compatibility with `mbx-cache`, embedding a host CPU/memory/test scheduler inside the cache (`quest gate` and OS cgroups own admission), replacing `./target` with managed symlinks, or shipping a custom `rustc` fork in v1 (tracked separately in [the rustc fork ledger](/quest/m4/fork.md)).

## Related

- [vango: Cargo replacement over stock rustc](/quest/m1/vango/README.md) - reuses `vango-cache` and `vangod` directly for DAG builds, canonical-mount seeded incremental, and `vango test` verdict caching
- [Waiting: a rustc fork](/quest/m4/fork.md) - tracks post-rollout `rustc`-only incremental caching levers once stock-`rustc` live hit rates are measured
