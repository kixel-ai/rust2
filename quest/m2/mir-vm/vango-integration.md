# [S] Wire mir-vm into vango as vango test --yolo and --mir

## Goal

Integrate `driver/vm` into `vango`'s workspace DAG scheduler ([graph-and-cache](/quest/m1/vango/graph-and-cache.md)) as `vango test --yolo` (Tier 0 opt-in no-borrowck MIR VM), `vango test --yolo --prove` (monotonic in-process Tier 0 -> Tier 1 `tcx.analysis(())` promotion), and `vango test --mir` (Tier 1 checked MIR VM), cache `.r2ir` bytecode artifacts and compiler diagnostics in `vango`'s store, retire `driver/vm`'s temporary standalone cached-args runner, and eliminate Cargo invocation overhead and LLVM/linker rebuilds on warm edits across multi-crate workspaces with zero config files.

## Plan

Settled in [mir-vm epic](/quest/m2/mir-vm/README.md): ✅ drop the separate `warm-cargo` wrapper and reuse `vango`'s workspace DAG, manifest/lockfile reader, build-script runner, and content-addressed cache from [graph-and-cache](/quest/m1/vango/graph-and-cache.md), storing `.r2ir` bytecode artifacts alongside `.rmeta` (rejected: maintaining a parallel Cargo wrapper beside `vango`; keeping `mir-vm` one-shot without `.r2ir` caching).

- **In-process execution and `.r2ir` caching from `vango`'s DAG:**
  - When invoked with `vango test --yolo`, `vango test --yolo --prove`, or `vango test --mir`, check `vango`'s content-addressed cache for a matching `.r2ir` bytecode entry (keyed by `(driver_vm_digest, rustc_version, dep_info_input_hashes, build_script_output_hashes, dep_content_hashes, cfg_and_flags, selected_tests, proof_tier)`). Allow a compiler-free cache hit for `--yolo --prove` and `--mir` **only** when the cached entry records `proof_tier = checked` (full `tcx.analysis(())` passed with zero errors for those exact inputs), treating any `yolo`-only entry as a cache miss for `--prove` or `--mir`. Store compiler diagnostics with each `.r2ir` entry and replay them on every cache hit with `vango`'s warn-to-deny promotion (matching [graph-and-cache](/quest/m1/vango/graph-and-cache.md)) so warnings are never dropped. On miss, point `rustc` at `rust2-driver`'s host-target MIR sysroot, schedule dependency `.rmeta` builds against that sysroot with `-Zalways-encode-mir -Zmir-opt-level=0` in `vango`'s cache, and invoke `driver/vm` directly with the target crate's resolved `rustc` arguments and `--extern` graph, writing the resulting `.r2ir` and diagnostics back to the cache and skipping LLVM codegen and linking.
  - **Transitive hub-edit metadata refresh (sound on stock `rustc`):** when a selected test crate depends on an edited hub crate directly or through intermediate workspace crates, refresh `.rmeta` (with `-Zalways-encode-mir`) in dependency order for every affected intermediate crate on the dependency paths from the edited hub to the selected test crate (avoiding stock `rustc`'s E0460 SVH mismatch), skipping only crates off those paths and skipping LLVM/linking for all of them.
  - Preserve explicit proof-tier boundaries: pre-execution static refusal rejects unsupported `unsafe`/FFI/threaded constructs with source spans and never silently falls back to native execution behind `--yolo` or `--mir`.
  - Retire `driver/vm`'s temporary `--save-args` / `--args-file` runner once `vango test --yolo` and `vango test --mir` pass, keeping `driver/vm` focused on its library API and single-crate `rustc_driver` CLI.
- **Verification and benchmark:**
  - Verify automatic cache invalidation (both `.rmeta` and `.r2ir`) across body edits, transitive hub-to-downstream edits, `include_str!`/`env!` changes, added/removed modules, feature flag changes, `Cargo.toml`/`Cargo.lock` edits, `build.rs` edits, proc-macro edits, `--filter` selection changes, and `driver/vm` rebuilds; verify a `yolo`-only `.r2ir` entry is treated as a cache miss for `--yolo --prove` and `--mir`; and verify compiler warnings stored with a `.r2ir` entry replay on cache hits with warn-to-deny promotion.
  - Extend [the build-speed benchmark](/bench/build/README.md) with end-to-end same-test edit-to-verdict `perf stat` retired instructions and CPU-seconds for `vango test --yolo`, `vango test --yolo --prove`, and `vango test --mir` vs native `vango test` and `cargo test` on `codec-fixture`, `kla` (27 serial unit tests), and `moq-net` hub edits.

## Hosts

- linux - [the build-speed benchmark](/bench/build/README.md) runs in a Linux Nix dev shell that reads perf counters

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m1/vango/graph-and-cache.md) - provides the `vango` crate, DAG scheduler, and content-addressed cache that `vango test --yolo` and `vango test --mir` plug into
- [Build driver/vm crate and safe generational-arena MIR VM](/quest/m2/mir-vm/vm-core.md) - provides the reusable `driver/vm` library API, `--yolo --prove` reuse, and CLI contract
- [Lower MIR to flat bytecode, pass kla and moq-net pure tests, and benchmark CPU](/quest/m2/mir-vm/bytecode-and-std.md) - supplies the fast `.r2ir` bytecode backend, `kla`/`moq-net` shims, and `bench/build` variants that this quest extends

## Related

- [vango: Cargo replacement over stock rustc](/quest/m1/vango/README.md) - companion epic owning `vango`'s DAG, cache, and native `rustc` lanes
