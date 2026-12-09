# [M] Spike macOS warm test-host fork and tiny dylib hot-patch

## Goal

On macOS (`mini`), prototype a warm resident test-host process that `fork()`s clean per-test-batch children and loads a tiny (~20 KB) patched `.dylib` per edit to bypass Apple AMFI's `~800 ms` first-launch verification penalty on freshly linked 150 MB binaries ([bench/build/README.md](/bench/build/README.md)) once `vango`'s ELF/Mach-O splicing brings compile+splice under `100 ms`.

Non-goals: running a resident `dlopen` host on Linux (where `moq-relay` already reaches edited code in `31 ms`, making `OnceLock`/TLS/static-state and `dlclose` hazards worse than the ~20 ms ceiling).

## Plan

Decided 2026-12-09 (maintainer, `/quest-plan`): ✅ defer warm resident `fork()` + tiny `.dylib` hot-patching to macOS-only `m3` behind [elf-splicing](/quest/m1/vango/elf-splicing.md) (rejected: building a Linux warm resident `dlopen` host in `m1`).

- Measure whether `dlopen` of a freshly signed ~20 KB `.dylib` inside a `fork()`ed child of a warm macOS host cuts `mini`'s `~800 ms` AMFI tax down toward the `15 ms` warm-binary floor while keeping per-batch `OnceLock`/TLS/static isolation intact via `fork()`.
- Record edit-to-run and edit-to-test-verdict wall and CPU times on `mini` in [the build-speed benchmark](/bench/build/README.md) and decide whether to adopt for macOS dev runs.

## Hosts

- macos - targets macOS AMFI first-launch overhead on `mini`

## Required

- [ELF CGU and surgical overlay splicing and early cutoff in vango](/quest/m1/vango/elf-splicing.md) - must first bring compile+patch below `100 ms` so macOS's `800 ms` launch tax is the bottleneck

## Related

- [Per-test affected selection in vango test](/quest/m1/vango/affected-tests.md) - companion inner-loop `test-run` accelerator
