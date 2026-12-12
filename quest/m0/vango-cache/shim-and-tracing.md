# [L] Linux canonical mounts and incremental seeds for vango-shim

## Goal

On Linux, `vango-shim` runs cache misses in an unprivileged user and mount namespace (`unshare(CLONE_NEWUSER | CLONE_NEWNS)`, zero root). Workspace crates seed their `-C incremental` directories across worktrees from `main`-commit snapshots stored as ordinary `vangod` results. The seccomp read tracer ([kixel-ai/rust2#1669](https://github.com/kixel-ai/rust2/pull/1669), `vango_cache::Trace`) also covers `build.rs`'s undeclared reads. Everything else stays on the portable path that `vango-shim` already ships: tokenized path keys, dep-info, `--extern`, linker reports, and traced reads.

Non-goals: a second seed store beside `vangod`'s role-isolated CAS, an `LD_PRELOAD` tracer, replacing Cargo's scheduler ([`vango`](/vango/README.md#build-with-vango) already does), remote HTTP/2 or S3 transfer ([the remote cache](/vango/README.md#remote-cache)), switching `rust2` workflows off `mbx` before fleet deployment (owned by [rust2-cutover](/quest/m0/vango-cache/rust2-cutover.md)), or patching `rustc` ([the rustc fork ledger](/quest/m4/fork.md)).

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ Discover real inputs via verbatim flag hashing + linker depfiles + Linux unprivileged mount namespace and read tracing, rather than maintaining a static flag allowlist.
- ✅ Ship on stock `rustc` first.

Decided 2026-12-11 (maintainer, `/quest-run`, after `quest advise --quest` returned `revise`):
- ✅ Store seeds as `vangod` `ActionResult`s and reuse `CacheHit::restore`'s `FICLONE`, its `Mode::WRITABLE` restores, eviction, crash recovery, and role isolation. Do not build a second seed store.
- ✅ Use `seccomp_unotify` alone. `LD_PRELOAD` misses raw syscalls (`rustix`) and static binaries.
- ✅ Keep host paths, never `/vango/...`, in `OUT_DIR`, `cargo:rustc-env=`, `CARGO_MANIFEST_PATH`, `CARGO_BIN_EXE_*`, `CARGO_TARGET_TMPDIR`, and `-Wl,-rpath` whenever binaries run outside the namespace. Stock `cargo test` and `nextest` always run them outside.

[kixel-ai/rust2#1605](https://github.com/kixel-ai/rust2/pull/1605) shipped the portable shim (`vango/crates/vango-shim`). On this repository's `vango` workspace, a fresh worktree hit 66 of 102 units. The 36 misses are crates whose `env!`/`option_env!` reads `OUT_DIR` or `CARGO_BIN_EXE_*` (serde, serde_core, serde_json, thiserror, rustversion, blake3, libsqlite3-sys, and the test targets), plus every crate that depends on them, since the rebuilt rlib embeds the other path. `bench/build/vango-shim.sh` reruns the measurement; with `--all-targets` on 2026-12-12 a fresh worktree hit 165 of 195 units, traced and untraced alike.

[kixel-ai/rust2#1669](https://github.com/kixel-ai/rust2/pull/1669) shipped the tracer as `vango_cache::Trace`, which `vango-shim` runs on every Linux miss where a filter installs, with the mode in the invocation key. It keys a read file by content, a looked-at directory by being one, a listed directory by its entry names, and a probed missing path by its absence. It leaves out what the action wrote or made, `/proc`, `/sys`, `/dev`, the sysroot, `-C incremental`, rustc's `-L dependency=` directories, and listings in Cargo's target directory, and its supervisor answers until no filtered process remains.

Implementation:
- A reusable Linux execution module in `vango-cache`, the library crate `vango-shim` and later `vango` ([seeded-incremental](/quest/m1/vango/seeded-incremental.md)) both import. It binds the worktree and output directories under a canonical root inside the namespace, falls back to the portable path where unprivileged namespaces are unavailable (nested sandboxes), and refuses no compile for it. The shim is multithreaded once it looks a result up, so `unshare` runs in the forked child, beside the tracer's `pre_exec` hook. Put the execution mode in the invocation key, as the tracer's is, and fail tests that land on the wrong mode rather than skipping.
- Decide which embedded paths may canonicalize under stock Cargo without breaking binaries that run outside the namespace. Compare the measured hit rate against the runtime-path contract above, and keep raw `env-dep` keying wherever a canonical path would reach a runtime read.
- Incremental seeds for workspace crates, keyed by `(repo, base commit, toolchain, profile, target, features, emit, driver, flags, cfg)`. They are refreshed on clean `main` builds and restored on a fresh worktree's first build.
- Trace `build.rs` runs with `vango_cache::Trace`, so a script without `rerun-if-changed` caches on what it read.
- Verification: the moq-relay fresh-worktree first-edit benchmark against `mbx`'s `1,157G`, a `build.rs` reading an undeclared file (a miss after the file changes), and stock `cargo test` / `nextest` fixture paths (`nightly/ts/tests/runtime.rs`, `ffi/tests/fixtures.rs`) across two worktrees.

## Hosts

- linux - unprivileged user and mount namespaces and `FICLONE`

## Waiting

- Maintainer: Split this quest? [kixel-ai/rust2#1669](https://github.com/kixel-ai/rust2/pull/1669) lands only the seccomp tracer, verified by a proc macro reading an undeclared file across worktrees, and this quest keeps the namespace runner and seeds, verified by the first-edit benchmark and the two-worktree `cargo test` / `nextest` fixtures. The 2026-12-12 pre-start advisor proposed it: the tracer needs neither namespaces nor seeds, and each brings its own async-signal-safe `pre_exec` code.
  - Split (Recommended) - the tracer merges now and unblocks build-script tracing, and each PR's unsafe child-side code is reviewed on its own
  - One PR - #1669 grows to the namespace runner, seeds, a `vangod` protocol change, and three benchmarks before anything merges
- Maintainer: How should incremental seeds be keyed, committed, and kept off the remote? The plan's tuple re-derives by hand what `Session::invocation` already hashes verbatim, and "refreshed on clean `main` builds" needs git calls in every rustc invocation, since the shim keeps no build state. Any seed stored as an ordinary result is also queued for remote upload (`daemon.rs`, `link.enqueue` after every stored commit), which this quest's non-goals rule out.
  - Advisor's design (Recommended) - key a seed by the action key of the compile that produced it; on a miss with no local session, restore the seed of the recent observation from `input_sets(invocation)` sharing the most inputs; commit a seed only when rustc started without a local session, so edit loops never pay for hashing or upload; add a local-only marker to `Submission` and the protocol so seed commits never reach `link.enqueue`
  - Plan as written - key by the `(repo, base commit, toolchain, profile, target, features, emit, driver, flags, cfg)` tuple refreshed on clean `main` builds, spelling out how the wrapper detects a clean `main` per invocation and what that costs, and still adding the local-only marker
- Maintainer: Settle canonicalization now instead of the open "decide which embedded paths may canonicalize" bullet? The 36 fresh-worktree misses come from `env-dep` values (`OUT_DIR`, `CARGO_BIN_EXE_*`) that the 2026-12-11 decision already keeps on host paths, and `nightly/ts/tests/runtime.rs` reads `env!("CARGO_MANIFEST_DIR")` at run time outside any namespace, though that decision's list omits `CARGO_MANIFEST_DIR`.
  - Decide it as the advisor words it (Recommended) - the namespace canonicalizes only the working directory, `--out-dir`, `-C incremental`, and `--extern` / `-L` locations under the target directory; every environment value, including `CARGO_MANIFEST_DIR`, keeps its host path; the fresh-worktree hit rate is unchanged by design; and a benchmark case with a workspace crate using `env!("CARGO_MANIFEST_DIR")` confirms seeds still reuse with host values
  - Keep it open - the implementer measures each embedded path's hit rate against the runtime-path contract, risking a mid-PR redesign or a `CARGO_MANIFEST_DIR` regression in the fixture tests
- Maintainer: Move `build.rs` tracing to [build-scripts](/quest/m0/vango-cache/build-scripts.md)? Stock Cargo has no build-script wrapper, so this quest's shim never runs a `build.rs`; build-scripts' trampoline ([kixel-ai/rust2#1661](https://github.com/kixel-ai/rust2/pull/1661)) does, and leaves a script without `rerun-if-changed` uncached until a tracer exists.
  - Move it (Recommended) - drop `build.rs` from this Goal and its verification; build-scripts' trampoline runs the script under `vango_cache::Trace` and owns the undeclared-read test
  - Keep it here - this quest wires the tracer into build-scripts' trampoline after it merges, and orders itself after it

## Related

- [Cut rust2 workflows over to vangod and vango-shim after fleet deployment](/quest/m0/vango-cache/rust2-cutover.md) - switches active `rust2` workflows off `mbx`
- [Cache build-script runs and HOST_CC/HOST_CXX compiles in vango-shim](/quest/m0/vango-cache/build-scripts.md) - consumes `vango_cache::Trace` for build-script runs
