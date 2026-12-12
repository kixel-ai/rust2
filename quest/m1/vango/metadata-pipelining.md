# [M] Start vango's dependents once their dependency's metadata is written

## Goal

`vango` starts a library's dependents as soon as rustc writes its `.rmeta`, as Cargo's pipelining does, instead of after the whole compile, so a cold build's wall time matches Cargo's. [The vango benchmark](/bench/build/README.md#vango-against-cargo) measured a cold `moq` test build at 41.2 s wall against Cargo's 36.8 s for the same instructions (1947G against 1940G), and rust2's vango crates at 12.2 s against 10.1 s.

Non-goals: changing action keys or what the cache stores; a check build, which already emits metadata only.

## Plan

- Read rustc's `artifact` JSON notices (`--json=artifacts` is already passed) on the compile's stderr, and release a dependent that needs only metadata (a library compile or check) once its dependency's `.rmeta` notice arrives, while a link waits for the whole compile.
- A dependent started from metadata keys on the `.rmeta`'s content, so its key and its cache hits stay the same whether its dependency compiled or restored.
- Measure with `bench/build/vango.sh` and record the cold wall time against Cargo's.

Found in [PR #1658](https://github.com/kixel-ai/rust2/pull/1658).
