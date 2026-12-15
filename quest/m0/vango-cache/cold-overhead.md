# [S] Cut vango-shim's cold wall time from 1.09× to at most 1.05× uncached

## Goal

On a quiet Linux host, a cold `vango-shim` build's median wall time is at most 1.05× uncached Cargo's, with a tight spread, over alternating pairs from [the shim benchmark](/bench/build/vango-shim.sh) `--pairs`.
Bound the overhead in total CPU time and retired instructions across the whole build, including detached work: the benchmark reports each leg's Cargo wall time, drain time, CPU time, and retired instructions, the last two including detached work and the daemon's.

## Plan

[The parent-side C compiler broker](https://github.com/kixel-ai/rust2/pull/1859) cut warm wall time from [1.7564×](https://github.com/kixel-ai/rust2/commit/1efc6ff5a49a14181b1977f71a2e9829ac6578f8) to 1.0909× uncached. Eight warm and all ten empty pairs exceeded 1.05×. The median warm excess (`cold − 1.05 × uncached`) was 0.697 s. Median uncached/cold drain was 1.90/6.95 ms warm and 1.55/12.75 ms empty.

On 2026-12-14, `desktop` (Intel Core Ultra 7 270K Plus, x86_64 Linux) ran `nix develop .#build-bench --command quest gate bench/build/vango-shim.sh --pairs 10 --jobs 8` on [the broker revision](https://github.com/kixel-ai/rust2/commit/f98a3e0779cf944192a6f00699dca997f127f988), then repeated it with `--empty-memos`. Each series alternated build order and reset the target, store and daemon per leg. Warm memos had one untimed warmup. Every cold leg stored 529 actions and 289 blobs with zero hits. Ratios are paired before taking medians. CPU and instructions include detached work and the daemon.

| Memos | Measure | Uncached median | Cold median | Median ratio | Middle 50% | Range |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Warm | Cargo wall | 17.019 s | 18.549 s | 1.0909× | 1.0691–1.1014× | 1.0207–1.1137× |
| Warm | Total CPU | 105.164 s | 114.108 s | 1.0848× | 1.0796–1.0882× | 1.0700–1.0930× |
| Warm | Retired instructions | 820.434 G | 871.808 G | 1.0625× | 1.0624–1.0628× | 1.0616–1.0629× |
| Empty | Cargo wall | 16.755 s | 18.657 s | 1.1172× | 1.1039–1.1503× | 1.0939–1.1724× |
| Empty | Total CPU | 104.989 s | 113.850 s | 1.0852× | 1.0836–1.0867× | 1.0763–1.0899× |
| Empty | Retired instructions | 820.316 G | 875.229 G | 1.0669× | 1.0668–1.0670× | 1.0666–1.0677× |

[Compiler tracing and assembly brokering](https://github.com/kixel-ai/rust2/pull/1865) deduplicated compiler observations, memoized assembler scans with C header digests and moved already-uncacheable assembly out of the script trace. On 2026-12-15 the merged-base build on `desktop` measured 1.0808× warm (middle half 1.0285–1.1126×) and 1.0745× empty (1.0629–1.1306×) with the same commands. Each cold leg stored 530 actions and 299 blobs with zero hits. Warm CPU and instruction ratios were 1.0683× and 1.0582×. Empty ratios were 1.0834× and 1.0619×. Host contention made wall measurements noisy. A separate comparison against the same shim with local assembly measured 0.9803× wall across ten alternating pairs, with seven faster.

The final binary’s trace and mount capability probes together took under 2 ms in the initial profile. Measure their build-wide contribution. The missing-module and linker-wrapper tests both reproduced stale hits with tracing disabled. Any reduction in tracing below must first cover those inputs. Keep probes and preprocessing local while [declared-input scripts can miss driver configuration reads](https://github.com/kixel-ai/rust2/issues/1911).

1. Profile the `vango` binary first. In a separate instrumented empty pair it took 3.05 s uncached and 4.15 s cold. Split the extra 1.10 s among rustc seccomp stops, the `link.rs` trampoline and GCC stops, per-unit `Trace::probe()` and `Mounts::probe()` forks, and hashing/scanning in `compile.rs` / `cc.rs` before `background.detach()` (including replacing `cc.rs`'s UTF-8 `read_to_string` header `.incbin` scan with byte search and switching `native.rs`/`cc.rs`/`script.rs` root scans to `memchr::memmem`). Correlate Cargo timings with per-unit elapsed time; build-wide counts (381,346 rustc stops and 214,672 GCC stops) cannot attribute that delay.
2. Memoize host `Trace::probe()` capability and validated mount-plan support safely (keyed on kernel/uid/namespace, preserving real mount-plan validation) rather than re-probing via fork/`pivot_root` on every invocation. Keep `background::split()` before multi-threaded runtime initialization on Unix (and before `Session::new` on Windows) unless a measured alternative runs lookup single-threaded before forking or hands off prepared state cleanly without double-hashing or multi-threaded fork deadlocks.
3. Broker rustc's linker from `compile.rs` and `link.rs` outside the trace. Use the existing GNU `--dependency-file` report and check that edits to linked files invalidate hits. Keep unsupported or incomplete reports uncacheable.
4. Skip seccomp for plain rustc units with no proc-macro `--extern` dependencies once dep-info and link inputs cover their reads. Retain full tracing, including `readlink` and `readlinkat` where available, for proc macros, their consumers and build scripts. Verify undeclared reads and symlink changes still invalidate hits.
5. Deduplicate repeated `stat` and `lstat` work in `trace/seccomp.rs` (skipping ignored paths and unused `Read.observed` stats for `compile.rs`) and `compile.rs` before detaching. Preserve the distinction between following a link and observing the link itself.
6. Repeat both series on the same quiet host and report the paired spread and whole-build counters. Keep the warm wall goal as the prerequisite for [fleet comparison](/quest/m0/vango-cache/parity-and-cutover.md).
