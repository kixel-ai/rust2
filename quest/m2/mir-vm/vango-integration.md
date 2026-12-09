# [S] Wire mir-vm into vango as vango test --yolo and --mir

## Goal

Integrate `driver/vm` into `vango`'s workspace DAG scheduler (planned in [kixel-ai/rust2#1554](https://github.com/kixel-ai/rust2/pull/1554)) as `vango test --yolo` (Tier 0 opt-in no-borrowck MIR VM) and `vango test --mir` (Tier 1 checked MIR VM), retire `driver/vm`'s temporary standalone cached-args runner, and eliminate Cargo invocation overhead and LLVM/linker rebuilds on warm edits across multi-crate workspaces with zero config files.

## Plan

Settled in [mir-vm epic](/quest/m2/mir-vm/README.md): ✅ drop the separate `warm-cargo` wrapper and reuse `vango`'s workspace DAG, manifest/lockfile reader, build-script runner, and content-addressed `.rmeta` cache from `#1554` (rejected: maintaining a parallel Cargo wrapper beside `vango`).

- **In-process execution from `vango`'s DAG:**
  - When invoked with `vango test --yolo` or `vango test --mir`, point `rustc` at `rust2-driver`'s host-target MIR sysroot, schedule dependency `.rmeta` builds against that sysroot with `-Zalways-encode-mir -Zmir-opt-level=0` in `vango`'s content-addressed cache, and invoke `driver/vm` directly with the target crate's resolved `rustc` arguments and `--extern` graph, skipping LLVM codegen and linking.
  - **Transitive hub-edit metadata refresh (sound on stock `rustc`):** when a selected test crate depends on an edited hub crate directly or through intermediate workspace crates, refresh `.rmeta` (with `-Zalways-encode-mir`) in dependency order for every affected intermediate crate on the dependency paths from the edited hub to the selected test crate (avoiding stock `rustc`'s E0460 SVH mismatch), skipping only crates off those paths and skipping LLVM/linking for all of them.
  - Preserve explicit proof-tier boundaries: pre-execution static refusal rejects unsupported `unsafe`/FFI/threaded constructs with source spans and never silently falls back to native execution behind `--yolo` or `--mir`.
  - Retire `driver/vm`'s temporary `--save-args` / `--args-file` runner once `vango test --yolo` and `vango test --mir` pass, keeping `driver/vm` focused on its library API and single-crate `rustc_driver` CLI.
- **Verification and benchmark:**
  - Verify automatic cache invalidation across body edits, transitive hub-to-downstream edits, added/removed modules, feature flag changes, `Cargo.toml`/`Cargo.lock` edits, `build.rs` edits, and proc-macro edits.
  - Extend [the build-speed benchmark](/bench/build/README.md) with end-to-end same-test edit-to-verdict `perf stat` retired instructions and CPU-seconds for `vango test --yolo` and `vango test --mir` vs native `vango test` and `cargo test` on `codec-fixture`, `kla` (27 serial unit tests), and `moq-net` hub edits.

## Waiting

- kixel-ai/rust2: [kixel-ai/rust2#1554](https://github.com/kixel-ai/rust2/pull/1554) and its `vango` workspace DAG quest (`quest/m2/vango/graph-and-cache.md`) land on `main`, providing the `vango` crate and DAG scheduler that `vango test --yolo` and `vango test --mir` plug into. Check that `vango` builds and passes its workspace DAG tests on `main`.

## Required

- [Build driver/vm crate and safe generational-arena MIR VM](/quest/m2/mir-vm/vm-core.md) - provides the reusable `driver/vm` library API and CLI contract
- [Lower MIR to flat bytecode, pass kla and moq-net pure tests, and benchmark CPU](/quest/m2/mir-vm/bytecode-and-std.md) - supplies the fast bytecode backend, `kla`/`moq-net` shims, and `bench/build` variants that this quest extends

## Related

- [kixel-ai/rust2#1554](https://github.com/kixel-ai/rust2/pull/1554) - plans `vango`'s workspace DAG, content-addressed cache, and native `rustc` lanes
