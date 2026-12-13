# [L] Linux canonical mounts and incremental seeds for vango-shim

## Goal

On Linux, `vango-shim` runs only rustc cache misses carrying `-C incremental` in an unprivileged user and mount namespace (`unshare(CLONE_NEWUSER | CLONE_NEWNS)`, zero root). Workspace crates seed their `-C incremental` directories across worktrees from local-only snapshots stored as ordinary `vangod` results. Everything else stays on the portable path that `vango-shim` already ships: tokenized path keys, dep-info, `--extern`, linker reports, and traced reads.

Non-goals: a second seed store beside `vangod`'s role-isolated CAS, an `LD_PRELOAD` tracer, replacing Cargo's scheduler ([`vango`](/vango/README.md#build-with-vango) already does), remote HTTP/2 or S3 transfer ([the remote cache](/vango/README.md#remote-cache)), switching `rust2` workflows off `mbx` before fleet deployment (owned by [rust2-cutover](/quest/m0/vango-cache/rust2-cutover.md)), or patching `rustc` ([the rustc fork ledger](/quest/m4/fork.md)).

## Plan

Decided 2026-12-12 (maintainer, /quest-run): Only compiles carrying `-C incremental` use a namespace and add its mode to the invocation key. Crates.io dependencies, release builds, rustdoc and `CARGO_INCREMENTAL=0` keep the portable path. Rejected “namespace every Linux miss” because it splits the shared Linux cache against hosts without user namespaces for no hit-rate gain.

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ Discover real inputs via verbatim flag hashing + linker depfiles + Linux unprivileged mount namespace and read tracing, rather than maintaining a static flag allowlist.
- ✅ Ship on stock `rustc` first.

Decided 2026-12-11 (maintainer, `/quest-run`, after `quest advise --quest` returned `revise`):
- ✅ Store seeds as `vangod` `ActionResult`s and reuse `CacheHit::restore`'s `FICLONE`, its `Mode::WRITABLE` restores, eviction, crash recovery, and role isolation. Do not build a second seed store.
- ✅ Use `seccomp_unotify` alone. `LD_PRELOAD` misses raw syscalls (`rustix`) and static binaries.
- ✅ Keep host paths, never `/vango/...`, in `OUT_DIR`, `cargo:rustc-env=`, `CARGO_MANIFEST_PATH`, `CARGO_BIN_EXE_*`, `CARGO_TARGET_TMPDIR`, and `-Wl,-rpath` whenever binaries run outside the namespace. Stock `cargo test` and `nextest` always run them outside.

Decided 2026-12-12 (maintainer, on [kixel-ai/rust2#1669](https://github.com/kixel-ai/rust2/pull/1669)):
- ✅ Split: #1669 lands only the seccomp read tracer; this quest keeps the namespace runner, seeds, and canonicalization (rejected: one PR).
- ✅ Seeds follow the advisor's design (rejected: the `(repo, base commit, …)` tuple refreshed on clean `main` builds, which needs git calls in every rustc invocation).
- ✅ Canonicalize only the paths the advisor names, keeping every environment value on its host path (rejected: leaving it open to measure each embedded path).
- ✅ `build.rs` tracing moves to [build-scripts](/quest/m0/vango-cache/build-scripts.md), whose trampoline runs build scripts (rejected: wiring it here after that quest merges).

[kixel-ai/rust2#1605](https://github.com/kixel-ai/rust2/pull/1605) shipped the portable shim (`vango/crates/vango-shim`). On this repository's `vango` workspace, a fresh worktree hit 66 of 102 units. The 36 misses are crates whose `env!`/`option_env!` reads `OUT_DIR` or `CARGO_BIN_EXE_*` (serde, serde_core, serde_json, thiserror, rustversion, blake3, libsqlite3-sys, and the test targets), plus every crate that depends on them, since the rebuilt rlib embeds the other path. `bench/build/vango-shim.sh` reruns the measurement; with `--all-targets` on 2026-12-12 a fresh worktree hit 165 of 195 units, traced and untraced alike. A `rust2-ffi` export of `ffi/fixtures/api` from a second worktree hits all but 5 of its 77 actions, the same class: jni, serde, serde_core, serde_json, and thiserror ([kixel-ai/rust2#1664](https://github.com/kixel-ai/rust2/pull/1664)).

[kixel-ai/rust2#1669](https://github.com/kixel-ai/rust2/pull/1669) shipped the tracer as `vango_cache::Trace`, which `vango-shim` runs on every Linux miss where a filter installs, with the mode in the invocation key. It keys a read file by content, a looked-at directory by being one, a listed directory by its entry names, and a probed missing path by its absence. It leaves out what the action wrote or made, `/proc`, `/sys`, `/dev`, the sysroot, `-C incremental`, and rustc's `-L dependency=` directories, and its supervisor answers until no filtered process remains, with the shim as subreaper of what rustc orphans.

Implementation:
- A reusable Linux execution module in `vango-cache`, the library crate `vango-shim` and later `vango` ([seeded-incremental](/quest/m1/vango/seeded-incremental.md)) both import. It binds the worktree and output directories under a canonical root inside the namespace, falls back to the portable path where unprivileged namespaces are unavailable (nested sandboxes), and refuses no compile for it. The shim is multithreaded once it looks a result up, so `unshare` runs in the forked child, beside the tracer's `pre_exec` hook. Put the execution mode in the invocation key, as the tracer's is, and fail tests that land on the wrong mode rather than skipping.
- Canonicalization: the namespace canonicalizes only the working directory, `--out-dir`, `-C incremental`, and `--extern` / `-L` locations under the target directory. Every environment value, `CARGO_MANIFEST_DIR` included, keeps its host path and its raw `env-dep` keying, so the fresh-worktree hit rate is unchanged by design; `nightly/ts/tests/runtime.rs` reads `env!("CARGO_MANIFEST_DIR")` at run time outside any namespace.
- Incremental seeds for workspace crates, stored as ordinary `vangod` results:
  - Key a seed by the action key of the compile that produced it.
  - On a miss with no local session, restore the seed of the recent observation from `input_sets(invocation)` sharing the most inputs.
  - Commit a seed only when rustc started without a local session, so edit loops never pay to hash and store one.
  - Add a local-only marker to `Submission` and the protocol, so seed commits never reach `link.enqueue` and the remote.
- Verification: the moq-relay fresh-worktree first-edit benchmark against `mbx`'s `1,157G`, a benchmark case with a workspace crate using `env!("CARGO_MANIFEST_DIR")` (seeds still reuse with host values), and stock `cargo test` / `nextest` fixture paths (`nightly/ts/tests/runtime.rs`, `ffi/tests/fixtures.rs`) across two worktrees.

## Hosts

- linux - unprivileged user and mount namespaces and `FICLONE`

## Related

- [Cut rust2 workflows over to vangod and vango-shim after fleet deployment](/quest/m0/vango-cache/rust2-cutover.md) - switches active `rust2` workflows off `mbx`
- [Cache build-script runs and HOST_CC/HOST_CXX compiles in vango-shim](/quest/m0/vango-cache/build-scripts.md) - traces build-script runs with `vango_cache::Trace`
