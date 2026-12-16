# [S] Cut vango-shim's cold wall time to at most 1.05× uncached

## Goal

On a quiet Linux host, a cold `vango-shim` build's median wall time is at most 1.05× uncached Cargo's, with a tight spread, over alternating pairs from [the shim benchmark](/bench/build/vango-shim.sh) `--pairs`.
Bound the overhead in total CPU time and retired instructions across the whole build, including detached work: the benchmark reports each leg's Cargo wall time, drain time, CPU time, and retired instructions, the last two including detached work and the daemon's.

## Plan

Decided 2026-12-16 (afk, /quest-afk): Keep the 1.05× goal and the [fleet comparison](/quest/m0/vango-cache/parity-and-cutover.md) prerequisite. Six of ten warm pairs exceeded the goal, with wide wall variation. Keep tracing where input reports miss reads.

[Probe reuse and input scanning](https://github.com/kixel-ai/rust2/pull/1935) measured the following on Linux x86_64 `desktop` on 2026-12-16. Each cold leg stored 599 actions and 382 blobs with zero hits. The host denies unprivileged user namespaces, so only the trace probe could reuse a success. The earlier [C broker](https://github.com/kixel-ai/rust2/pull/1859) workload had 529 actions. Compare paired ratios within a run.

| Memos | Metric | Uncached median | Cold median | Paired median | Middle 50% | Range |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| warm | Wall (s) | 24.302 | 25.317 | 1.0515× | 0.9787–1.0723 | 0.7400–1.0951 |
| warm | CPU (s) | 151.241 | 158.600 | 1.0568× | 1.0134–1.0781 | 0.9750–1.0856 |
| warm | Instructions (G) | 1042.150 | 1098.672 | 1.0532× | 1.0514–1.0547 | 1.0493–1.0573 |
| warm | Drain (ms) | 1.800 | 30.750 | 10.9722× | 3.9511–19.0833 | 0.4737–30.4667 |
| empty | Wall (s) | 30.242 | 30.689 | 1.0553× | 1.0114–1.1747 | 0.9348–1.2868 |
| empty | CPU (s) | 163.874 | 175.829 | 1.0969× | 1.0648–1.1078 | 1.0393–1.2331 |
| empty | Instructions (G) | 1047.559 | 1109.256 | 1.0580× | 1.0563–1.0610 | 1.0531–1.0623 |
| empty | Drain (ms) | 2.950 | 20.250 | 4.6367× | 1.2848–12.5990 | 0.2222–66.0000 |

An earlier instrumented empty pair on azure-x64 timed the vango binary at 8.8 s uncached and 13.2 s cold. Of 14,847 stops, 4,940 came from the linker trampoline and its children. Across the build, 275 trace probes took 251 ms and 24 mount probes took 254 ms in aggregate. Those costs overlap.

1. Correlate Cargo timings with per-unit elapsed time, starting with the vango binary. Measure both per-unit and build-wide trace and mount probe time after memoization. Split the critical path among rustc, the linker trampoline and GCC, and hashing and scanning before detach. Separate scheduler delay at seccomp stops from notification processing, hashing and upload. Keep `background::split()` before multithreaded runtime initialization on Unix and before `Session::new` on Windows. Measure successful mount reuse on a host with user namespaces.
2. Broker the linker outside the trace only once driver reads and failed searches are covered alongside GNU `--dependency-file`. Keep unsupported or incomplete reports uncacheable. Verify linked-object edits and `changed_linker_config_invalidates_hit`. Keep probes and preprocessing local while [driver configuration can go unobserved](https://github.com/kixel-ai/rust2/issues/1911).
3. Skip tracing plain rustc only where dep-info and link inputs also cover failed probes such as `foo/mod.rs` appearing beside `foo.rs`. Verify `appearing_module_alternative_invalidates_hit`. Keep full tracing including symlink observations for proc macros, their consumers and build scripts.
4. Deduplicate remaining `stat` and `lstat` calls in `trace/seccomp.rs` and `compile.rs` before detach. Skip ignored paths early and keep compiler-only observations free of unused `Read.observed` stats. Preserve separate observations of a link and its target.
5. Run `nix develop .#build-bench --command quest gate bench/build/vango-shim.sh --pairs 10 --jobs 8` and repeat with `--empty-memos` on the same quiet host. Report paired spread, drain and whole-build counters.
