# [M] Spike macOS warm test-host fork and tiny dylib hot-patch

## Goal

On macOS (`mini`), prototype a warm resident test-host process that `fork()`s clean per-test-batch children and loads a minimal ad-hoc signed `.dylib` patch produced by the spike itself (from a single dirty CGU or overlay compile), timing both compile+patch and `fork()`+`dlopen` to measure whether bypassing Apple AMFI's `~800 ms` first-launch verification penalty on freshly linked 150 MB binaries ([bench/build/README.md](/bench/build/README.md)) achieves sub-100 ms macOS edit-to-test-verdict.

Non-goals: running a resident `dlopen` host on Linux (where `moq-relay` already reaches edited code in `31 ms`, making `OnceLock`/TLS/static-state and `dlclose` hazards worse than the ~20 ms ceiling); implementing full Mach-O binary splicing in `elf-splicing.md`.

## Plan

Decided 2026-12-09 (maintainer, `/quest-plan`): ✅ defer warm resident `fork()` + tiny `.dylib` hot-patching to macOS-only `m3` (rejected: building a Linux warm resident `dlopen` host in `m1`).

- Produce a minimal signed `.dylib` patch directly inside this spike on `mini` (linking the single edited CGU or overlay `.o` against the warm host's exported symbols rather than depending on ELF64 binary splicing) and measure total compile + `.dylib` link + sign + `fork()` + `dlopen` wall and CPU time against a normal relinked binary.
- Measure whether `dlopen` of a freshly signed ~20 KB `.dylib` inside a `fork()`ed child of a warm macOS host cuts `mini`'s `~800 ms` AMFI tax down toward the `15 ms` warm-binary floor while keeping per-batch `OnceLock`/TLS/static isolation intact via `fork()`.
- Record edit-to-run and edit-to-test-verdict wall and CPU times on `mini` in [the build-speed benchmark](/bench/build/README.md) and decide whether to adopt for macOS dev runs.

## Hosts

- macos - targets macOS AMFI first-launch overhead on `mini`

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m1/vango/graph-and-cache.md) - provides the `vango` DAG and incremental build artifacts that produce the edited object

## Related

- [ELF CGU and surgical overlay splicing and early cutoff in vango](/quest/m1/vango/elf-splicing.md) - Linux ELF64 splicing counterpart and Track B overlay compile
- [Per-test affected selection in vango test](/quest/m1/vango/affected-tests.md) - companion inner-loop `test-run` accelerator
