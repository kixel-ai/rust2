# [S] Wire mir-vm into vango as vango test --yolo and --mir

## Goal

Integrate `driver/vm` into `vango`'s workspace DAG scheduler (planned in [kixel-ai/rust2#1554](https://github.com/kixel-ai/rust2/pull/1554)) as `vango test --yolo` (Tier 0 no-borrowck MIR VM) and `vango test --mir` (Tier 1 checked MIR VM), eliminating Cargo invocation overhead and LLVM/linker rebuilds on warm edits across multi-crate workspaces with zero config files.

## Plan

Settled in [mir-vm epic](/quest/m2/mir-vm/README.md): ✅ drop the separate `warm-cargo` wrapper and reuse `vango`'s workspace DAG, manifest/lockfile reader, build-script runner, and content-addressed `.rmeta` cache from `#1554` (rejected: maintaining a parallel Cargo wrapper beside `vango`).

- **In-process execution from `vango`'s DAG:**
  - When invoked with `vango test --yolo` or `vango test --mir`, schedule dependency `.rmeta` builds with `-Zalways-encode-mir -Zmir-opt-level=0` in `vango`'s content-addressed cache and invoke `driver/vm` directly with the target crate's resolved `rustc` arguments and `--extern` graph, stopping before `.rmeta`/LLVM/linking on the edited test crate.
  - When a downstream crate's test depends on an edited hub crate, refresh only the edited hub crate's MIR/metadata in `vango`'s DAG instead of rebuilding unrelated workspace targets.
  - Preserve explicit proof-tier boundaries: unsupported `unsafe`/FFI calls fail loud with source spans and never silently fall back to native execution behind `--yolo` or `--mir`.
- **Verification and benchmark:**
  - Verify automatic cache invalidation across body edits, added/removed modules, feature flag changes, `Cargo.toml`/`Cargo.lock` edits, `build.rs` edits, and proc-macro edits.
  - Extend `bench/mir-vm/README.md` with end-to-end `perf stat` retired instructions and CPU-seconds for `vango test --yolo` and `vango test --mir` vs native `vango test` and `cargo test` on `codec-fixture`, `kla`, and `moq-net` hub edits.

## Waiting

- kixel-ai/rust2: [kixel-ai/rust2#1554](https://github.com/kixel-ai/rust2/pull/1554) and its `vango` workspace DAG quest (`quest/m2/vango/graph-and-cache.md`) land on `main`, providing the `vango` crate and DAG scheduler that `vango test --yolo` and `vango test --mir` plug into. Check that `vango` builds and passes its workspace DAG tests on `main`.

## Required

- [Build driver/vm crate and safe generational-arena MIR VM](/quest/m2/mir-vm/vm-core.md) - provides the reusable `driver/vm` library API and CLI contract

## Related

- [Lower MIR to flat bytecode, pass kla and moq-net pure tests, and benchmark CPU](/quest/m2/mir-vm/bytecode-and-std.md) - supplies the fast bytecode backend and `bench/mir-vm/` suite
- [kixel-ai/rust2#1554](https://github.com/kixel-ai/rust2/pull/1554) - plans `vango`'s workspace DAG, content-addressed cache, and native `rustc` lanes
