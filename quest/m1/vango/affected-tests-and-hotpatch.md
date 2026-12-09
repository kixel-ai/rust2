# [M] Affected-test selection and warm resident test-host hot-patching

## Goal

Attack the `test-run` half of CI and inner-loop agent CPU (`281.6 CPU-s` / `774.5G` instructions on `moq`, 43% of warm CI) with two composable mechanisms in `vango`: (1) opt-in per-test coverage/symbol impact selection (`vango test --affected`) that runs only tests reachable from edited functions during an agent's inner loop while keeping the full suite for pre-merge gates, and (2) a warm resident test-host + `dlopen` hot-patch spike that eliminates macOS's `800 ms` AMFI first-launch tax and Linux dynamic-loader/runtime startup for `<5 ms` test re-execution.

Non-goals: weakening pre-merge CI coverage (the merge queue and final `just ci` always run the full suite); requiring per-repo test config files.

## Plan

- **Per-test symbol and coverage impact graph (`vango test --affected`):**
  - Even with 0 ms compile time, running all 6,447 `moq` tests burns `281.6 CPU-s`.
  - Record a per-test function/symbol reachability map once per `main` commit (evaluating two sources and comparing accuracy vs overhead: (a) LLVM `-C instrument-coverage` / profraw per-test function hits on `main`, and (b) static callgraph / CGU symbol reachability from each test entry point inside the unified test binary).
  - On an edit touching function set `F` (from `vango`'s AST diff or dirty CGU symbols), `vango test --affected` resolves the reverse index from `F` to the subset of tests that execute or statically reach `F`, plus any newly added/edited `#[test]` items and any test whose traced fixture files changed.
  - **Safety and conservative fallback:** whenever an edit touches a global initializer, build script, macro, trait impl with dynamic dispatch not resolved in the map, or a symbol absent from the map, fall back conservatively to running the whole owning target (or workspace) and print why. Measure recall (zero missed regressions across 20 real historical `moq` bugfix/regression commits) and CPU reduction (`test-run` instructions on single-function `moq-net` edits).
- **Warm resident test-host + `dlopen` hot-patch spike:**
  - On macOS (`mini`), Apple's AMFI/Gatekeeper check adds `~800 ms` to the first launch of every newly linked binary (`15 ms` on second launch, [bench/build/README.md](/bench/build/README.md)); on Linux, repeated process spawns pay dynamic loader + `libdeps_3p.so` + runtime initialization overhead.
  - Prototype a minimal warm resident test-host process (holding `libdeps_3p.so` and baseline test code mapped) that accepts an edit's tiny patched `.so` via `dlopen` (or in-memory trampoline update) and forks a clean child per test batch so tests remain isolated while paying zero AMFI and zero cold loader cost.
  - Measure edit-to-test-verdict wall time, CPU seconds, and isolation parity on both Linux (`nixos`/`desktop`) and macOS (`mini`) before deciding whether to adopt alongside or on top of [elf-splicing](/quest/m1/vango/elf-splicing.md).

## Required

- [Single-binary test linking, coalescing, and pre-linked deps in vango](/quest/m1/vango/test-linking.md) - provides the unified test binaries, `libdeps_3p.so`, and per-target launch table

## Related

- [Fold swole test into vango test](/quest/m1/vango/test-runner.md) - executes filtered test batches with timeouts and sandboxing
- [ELF CGU and surgical overlay splicing and early cutoff in vango](/quest/m1/vango/elf-splicing.md) - supplies dirty symbol sets and fast binary patching that pair with `--affected`
