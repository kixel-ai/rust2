# [S] Benchmark cached linker ThinLTO on Linux ELF

## Goal

Measure cached linker-driven ThinLTO (`-C linker-plugin-lto` + toolchain-bundled `gcc-ld/ld.lld` `--thinlto-cache-dir`) against stock `rustc -C lto=thin` and `moq`'s shipped `lto = "fat"` on Linux ELF (`moq-relay`), recording cold build, incremental release relink, binary size, and runtime speed in [bench/build/README.md](/bench/build/README.md) so we know whether `moq` (`profiling` / `release-checks`) or `vango-ecosystem` earns wiring cached linker ThinLTO into `vango`.

Non-goals: modifying `vango` in this quest, changing `moq`'s shipped `[profile.release]` (`lto = "fat"`), adding manual per-crate LTO allowlists, dropping third-party crates out of ThinLTO, or benchmarking `dylib`, `staticlib`, macOS, or Windows.

## Plan

Decided 2026-12-19 (maintainer, `/quest-plan` and Round 1 review on [kixel-ai/rust2#2036](https://github.com/kixel-ai/rust2/pull/2036)):
- ✅ **Rescope to an `[S]` measurement spike first** (rejected: building `vango` trampoline/jobserver/cache integration before proving payoff on a real consumer; dropping without measuring). Neither `rust2` nor `moq` currently sets `lto = "thin"`, and `-C linker-plugin-lto` leaves stock sysroot `std`/`core`/`alloc` and `Codegen::Both` crates as native objects instead of pulling their embedded `.llvmbc` into ThinLTO as `rustc -C lto=thin` does, so we must measure both the relink speedup and any size/runtime cost before committing to `vango` machinery.
- ✅ **Settled design constraints if the spike earns a follow-up `vango` implementation issue** (recorded so follow-up work does not relitigate them):
  - **Linux ELF first via toolchain-bundled `gcc-ld/ld.lld`** matching `rustc`'s LLVM version (rejected: Windows `lld-link` or macOS `ld64.lld` upfront; Apple `ld64` rejects `rustc` LLVM bitcode).
  - **Eligibility matches Cargo / `vango/crates/vango/src/unit.rs:662-678`**: `session.graph.codegen[index] == Codegen::Thin && external_link(unit)` (`bin`, `cdylib`, and ThinLTO `Mode::Test` binaries; never `dylib`, `staticlib`, or mixed crate-type targets). Keep stock `rustc -C lto=thin` when the sysroot lacks `gcc-ld/ld.lld` or when user flags explicitly select another linker.
  - **No third-party crate allowlist or dropping 3p crates from LTO** (rejected: workspace-only selective LTO via `-C embed-bitcode=no` on 3p crates).
  - **Per-user ThinLTO cache under `vango`'s existing owner/mode-checked state dir** (`<state_dir>/thinlto`, `vango-exec/src/state.rs:349-374`, already trace-excluded at `vango/crates/vango/src/cache.rs:935` and visible inside `Mounts` without a new bind-mount) capped via `--thinlto-cache-policy=cache_size_bytes=8g` and disabled under `--no-cache` (rejected: separate `XDG_CACHE_HOME/vango/thinlto`, per-target-dir cache, or uncapped/default prune policy).
  - **Jobserver-bounded `--thinlto-jobs` and action-key invariance**: acquire extra tokens non-blockingly inside `link.rs::exec()` via the inherited jobserver (verifying `rustc` keeps jobserver FDs open for its linker child, or using a dedicated token pipe) rather than `context.jobserver` in the parent, release them on linker exit, and inject per-run trampoline variables after `inputs.invocation(...)` (like `vango_exec::link::REPORT` at `exec.rs:956`) or filter them in `cache.rs` (like `VANGO_PRELINK`) so whole-binary `vangod` keys stay invariant across checkouts, `--jobs`, and `--no-cache` (rejected: fixed `--thinlto-jobs=1`, uncapped `--thinlto-jobs=all`).

Spike steps:
1. **Add a rerunnable benchmark script** under `bench/build/` (e.g., `bench/build/thinlto.sh`) pinned to `moq.toml` on Linux ELF using the workspace toolchain's `gcc-ld/ld.lld`, comparing three release arms of `moq-relay` under identical `--jobs` / CPU limits:
   - `fat`: `moq`'s shipped `[profile.release]` (`lto = "fat"`, `codegen-units = 1`),
   - `rustc-thin`: stock `rustc` ThinLTO (`CARGO_PROFILE_RELEASE_LTO=thin`),
   - `lld-thin-cached`: `-C linker-plugin-lto` on `moq-relay` and its LTO dependencies linked through toolchain-bundled `gcc-ld/ld.lld` with `-Wl,--thinlto-cache-dir=<dir>`, `-Wl,--thinlto-cache-policy=cache_size_bytes=8g`, and `-Wl,--thinlto-jobs=<n>` (also verify whether `--threads=1` caps `--thinlto-jobs` in the toolchain's `ld.lld`).
2. **Measure and record in [bench/build/README.md](/bench/build/README.md)**:
   - Cold release build wall time, CPU time, and retired instructions for all three arms.
   - Incremental release relink wall time, CPU time, retired instructions, and `ld.lld` link-phase time after a real `moq-net` body edit (via [bench/build/edit.sh](/bench/build/edit.sh) and verified with [bench/build/moq-relay.sh](/bench/build/moq-relay.sh)), plus cross-worktree ThinLTO cache reuse on a fresh target dir.
   - Stripped binary size and `moq-relay` runtime/throughput comparison across `fat`, `rustc-thin`, and `lld-thin-cached` to quantify the real cost of stock sysroot `std` (and any `Codegen::Both` crates) staying native under `-C linker-plugin-lto`.
3. **Outcome**:
   - If cached linker ThinLTO delivers a clear incremental relink win with acceptable binary size and runtime parity for a named consumer (`moq`'s `profiling` / `release-checks` or `vango-ecosystem` external `lto = "thin"` workspaces), file a follow-up GitHub issue referencing the measurements and the settled `vango` constraints above.
   - Otherwise record the negative result in [bench/build/README.md](/bench/build/README.md) and close out without adding `vango` linker-plugin LTO machinery.

Public API: none.

## Hosts

- linux - toolchain-bundled `gcc-ld/ld.lld` ThinLTO cache and Linux ELF `perf`/CPU measurements

## Related

- [vango: Cargo replacement over stock rustc](/quest/m1/vango/README.md) - linker trampoline, Linux tracer, and jobserver if a follow-up lands
- [Measure and trim fat-LTO build time in the binding package matrix](/quest/m1/ffi-release-lto-time.md) - FFI release LTO measurements
- [Build-speed benchmark](/bench/build/README.md) - records the spike measurements
