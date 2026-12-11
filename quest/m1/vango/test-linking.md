# [M] Single-binary test linking, coalescing, and pre-linked deps in vango

## Goal

`vango test` links compatible ELF test targets into one unified binary per `(target_triple, panic_strategy)` group (auto-isolating custom `#[global_allocator]` and `current_exe()`-introspecting targets, and falling back to per-target binaries on non-ELF/foreign targets), auto-coalesces eligible same-package `tests/*.rs` crates while preserving test-result parity, caches pre-linked third-party `libdeps_3p.so` for repeated single-binary dev/test links, passes single-threaded flags to `lld`, and emits the per-target launch table consumed by `vango`'s test runner and ELF splicer.

## Plan

Grounded in the 2026-12-09 single-test-binary spike on `swole`, `rust2-ffi`, and `moq` (`142b03bd`, 12 corpus packages, 28 targets, 6,447 tests; `rustc 1.98.1` / `1.102.0-nightly`, `incremental = false`, `debug = false`), and split from ELF binary splicing and early cutoff ([elf-splicing](/quest/m2/vango-elf-splicing.md)) in the 2026-12-09 consolidation `/quest-plan`:

- **Grouped unified workspace test binaries (ELF, stock stable `rustc`)**:
  - Partition test targets by `(target_triple, panic_strategy)` so host proc-macro tests never mix with cross-target tests and `panic=abort` targets never mix with `panic=unwind` targets from [profiles-and-abort](/quest/m1/vango/profiles-and-abort.md) (which would collide on `__rust_start_panic` or abort unwind tests).
  - Within each ELF group, collect each test target's `.rcgu.o` files without running `lld`, rename `main` to `__vango_entry_<tid>` with `llvm-objcopy`, inspect CGUs in-process with `object` to deduplicate allocator-shim CGUs by the symbols they define (not by assuming non-incremental `-cgu.` filenames) and auto-isolate into standalone executables any target that defines a custom `#[global_allocator]` (`__rustc::__rust_alloc`, e.g. 5 of 28 targets in `moq`) or references `std::env::current_exe` (so `current_exe()`-keyed verdict stamps such as `ffi/tests/loom/verdict.rs` across `future.rs`/`hold.rs`/`thread.rs` never collide across targets), skip empty 0-test `[[bin]]` test targets, generate a tiny `dispatch.c` switching on `VANGO_TEST_ID`, and link each group once.
  - Non-ELF and foreign targets (Windows MSVC/PE, macOS Mach-O, `wasm32`) keep per-target `libtest` binaries.
  - Emit a per-target launch table `(target_id -> executable_path, baseline_binary_digest, optional VANGO_TEST_ID, object/rlib digests, applied_patch_digests)` consumed by [test-runner](/quest/m1/vango/test-runner.md) for discovery, execution, and splice-safe per-target cache keys, by [affected-tests](/quest/m2/vango-affected-tests.md) to look up `main` coverage against `baseline_binary_digest`, and updated by [elf-splicing](/quest/m2/vango-elf-splicing.md) whenever an in-place body-edit splice or overlay is applied.
  - Spike results on Linux x86_64: **6.4x less link CPU** on `swole` (`1.59s -> 0.25s`, `82.2 -> 27.0 MB`), **4.2x** on `rust2-ffi` (`1.98s -> 0.47s`), and **7.6x** on `moq` (`20.26s -> ~2.66s`, `964.7 -> 402.1 MB`).
- **Single-threaded `lld`**: pass `--threads=1` when invoking ELF `lld` directly and `-Wl,--threads=1` when invoking `lld` through a compiler driver (`cc`), keeping linker defaults for linkers that reject `--threads=1` (GNU `ld.bfd`, Apple `ld64`, MSVC `link.exe`). Cuts `lld` link CPU **48 to 50%** across dev/test links on shared multi-core agent hosts.
- **Same-package integration test coalescing with explicit skip rules**: coalesce only integration targets whose manifest settings are identical (`required-features`, `harness = true`, `edition`, `test`), and keep as a separate harness binary any target that:
  - carries crate-level `#![...]` attributes (`#![feature]`, `#![recursion_limit]`, `#![no_std]`), `#[global_allocator]`, `crate::` references, or conflicting `mod common;` roots; or
  - introspects `current_exe()` or exact test names (e.g. `ffi/tests/thread.rs` invoking itself with `--list` / `--exact wake_schedules_drain`, unless coalescing preserves unprefixed names and `--exact` filters).
  Spike results: **-29.2% CPU** across all 11 `rust2-ffi` integration tests (`92.75s -> 65.71s`; **-52.9%** across the 10 non-`fixtures` suites) and **-50.7%** on `cargo-swole` (`2.11s -> 1.04s`). Verify exact test-result parity against stock Cargo on `moq` and `rust2`.
- **Cached third-party `libdeps_3p.so` for repeated single-binary links**: for dev/test builds of large single binaries linked repeatedly on ELF Linux (such as `moq-relay` or `moq.pro`'s 3.7 GiB `edge`), pre-link third-party `.rlib`s via `cc -shared -Wl,--allow-shlib-undefined -Wl,--whole-archive <3p.rlib> -Wl,--no-whole-archive`. Key the prelink action on the **content hashes of its input `.rlib` artifacts, linker identity/version, and linker arguments** (standard `vango` action key, never `Cargo.lock` alone) so toolchain bumps, profile switches, and `RUSTFLAGS` changes never reuse a stale `.so`. Spike result on `moq-relay`: `1.67 CPU-s -> 0.52 CPU-s` (**-69% / 3.2x**, `0.92s -> 0.52s` wall, passing across `kio`, `moq-json`, `qmux`, and `moq-crypto`). Skip `libdeps_3p.so` for multi-target unified test binaries, where static single-binary linking already drops third-party link cost to `0.31 CPU-s`.
- Measure `test-build`, `test-run`, and `test-edit` retired instructions and CPU time on `moq` in [the build-speed benchmark](/bench/build/README.md).

## Hosts

- linux - unified ELF test binaries, `llvm-objcopy`, `libdeps_3p.so`, and `bench/build` perf counters require Linux

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m1/vango/graph-and-cache.md) - provides the vango DAG and action cache

## Related

- [Unified host/target profiles and panic=abort builds in vango](/quest/m1/vango/profiles-and-abort.md) - supplies the `panic=abort` and `panic=unwind` lanes that define unified link groups
- [Core vango test runner, launch-table dispatch, and per-target vangod cache](/quest/m1/vango/test-runner.md) - consumes the per-target launch table and object/rlib digests
- [Eliminate duplicate lib and bin test compilation in vango](/quest/m2/vango-dedup-lib-test.md) - pairs single-binary linking with eliminating duplicate `lib`/`bin` compiles
- [ELF CGU and surgical overlay splicing and early cutoff in vango](/quest/m2/vango-elf-splicing.md) - splices dirty CGUs and surgical overlays directly into the binaries linked here
- [Per-test affected selection in vango test](/quest/m2/vango-affected-tests.md) - cuts inner-loop `test-run` CPU over the unified binaries built here
