# vango-ecosystem: external Rust workspace parity and benchmarks

## Goal

Make `vango` and `vangod` build, test, and benchmark representative external Rust ecosystem workspaces (`tokio`, `quinn`, `hyper`, `bevy`) cleanly without per-repo configuration — closing `vango-graph` Cargo bugs, adding essential Cargo CLI target selectors and lockfile-less fetch handoff, adding Hub TLS and `nextest`-class test ergonomics, and tracking pinned `tokio` and `quinn` benchmarks in [bench/build/README.md](/bench/build/README.md).

Non-goals: adding a `cargo --unit-graph` fallback inside `vango` (`vango-shim` covers exotic workspaces such as `rustc`, `-Z build-std`, and resolver-v1 `serde`), or weakening `vango test`'s default sandbox/preload isolation for our own repos (`--host` handles non-deterministic external suites).

## Related

- [vango: Cargo replacement over stock rustc](/quest/m1/vango/README.md) - core workspace orchestrator and shared caching core that this epic builds on
- [Build-speed benchmark](/bench/build/README.md) - records the pinned `tokio` and `quinn` benchmark baselines alongside `moq` and `rust2`
- [Cargo message formats](/quest/m2/vango-ecosystem/message-format.md) - handle diagnostics and unified test executables separately
