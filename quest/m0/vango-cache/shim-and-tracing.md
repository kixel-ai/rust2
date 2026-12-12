# [L] Linux canonical mounts, seccomp read tracing, and incremental seeds for vango-shim

## Goal

On Linux, `vango-shim` runs cache misses in an unprivileged user and mount namespace (`unshare(CLONE_NEWUSER | CLONE_NEWNS)`, zero root) with a `seccomp_unotify` read tracer. The tracer adds undeclared reads, such as a proc macro's or `build.rs`'s untracked files, to the action's input set. Workspace crates seed their `-C incremental` directories across worktrees from `main`-commit snapshots stored as ordinary `vangod` results. Everything else stays on the portable path that `vango-shim` already ships: tokenized path keys, dep-info, `--extern`, and linker reports.

Non-goals: a second seed store beside `vangod`'s role-isolated CAS, an `LD_PRELOAD` tracer, replacing Cargo's scheduler ([`vango`](/vango/README.md#build-with-vango) already does), remote HTTP/2 or S3 transfer ([the remote cache](/vango/README.md#remote-cache)), switching `rust2` workflows off `mbx` before fleet deployment (owned by [rust2-cutover](/quest/m0/vango-cache/rust2-cutover.md)), or patching `rustc` ([the rustc fork ledger](/quest/m4/fork.md)).

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ Discover real inputs via verbatim flag hashing + linker depfiles + Linux unprivileged mount namespace and read tracing, rather than maintaining a static flag allowlist.
- ✅ Ship on stock `rustc` first.

Decided 2026-12-11 (maintainer, `/quest-run`, after `quest advise --quest` returned `revise`):
- ✅ Store seeds as `vangod` `ActionResult`s and reuse `CacheHit::restore`'s `FICLONE`, its `Mode::WRITABLE` restores, eviction, crash recovery, and role isolation. Do not build a second seed store.
- ✅ Use `seccomp_unotify` alone. `LD_PRELOAD` misses raw syscalls (`rustix`) and static binaries.
- ✅ Keep host paths, never `/vango/...`, in `OUT_DIR`, `cargo:rustc-env=`, `CARGO_MANIFEST_PATH`, `CARGO_BIN_EXE_*`, `CARGO_TARGET_TMPDIR`, and `-Wl,-rpath` whenever binaries run outside the namespace. Stock `cargo test` and `nextest` always run them outside.

[kixel-ai/rust2#1605](https://github.com/kixel-ai/rust2/pull/1605) shipped the portable shim (`vango/crates/vango-shim`). On this repository's `vango` workspace, a fresh worktree hit 66 of 102 units. The 36 misses are crates whose `env!`/`option_env!` reads `OUT_DIR` or `CARGO_BIN_EXE_*` (serde, serde_core, serde_json, thiserror, rustversion, blake3, libsqlite3-sys, and the test targets), plus every crate that depends on them, since the rebuilt rlib embeds the other path. `bench/build/vango-shim.sh` reruns the measurement. A `rust2-ffi` export of `ffi/fixtures/api` from a second worktree hits all but 5 of its 77 actions, the same class: jni, serde, serde_core, serde_json, and thiserror ([kixel-ai/rust2#1664](https://github.com/kixel-ai/rust2/pull/1664)).

Implementation:
- A reusable Linux execution module in `vango-cache`, the library crate `vango-shim` and later `vango` ([seeded-incremental](/quest/m1/vango/seeded-incremental.md)) both import. It binds the worktree and output directories under a canonical root inside the namespace, falls back to the portable path where unprivileged namespaces are unavailable (nested sandboxes), and refuses no compile for it.
- A `seccomp_unotify` supervisor on cache misses. It records `openat`/`stat`/`readdir` paths, filters those under the sysroot and the outputs, and adds the rest to the input set by digest. Directory listings key on their entry names.
- Decide which embedded paths may canonicalize under stock Cargo without breaking binaries that run outside the namespace. Compare the measured hit rate against the runtime-path contract above, and keep raw `env-dep` keying wherever a canonical path would reach a runtime read.
- Incremental seeds for workspace crates, keyed by `(repo, base commit, toolchain, profile, target, features, emit, driver, flags, cfg)`. They are refreshed on clean `main` builds and restored on a fresh worktree's first build.
- Verification: the moq-relay fresh-worktree first-edit benchmark against `mbx`'s `1,157G`, a proc macro reading an undeclared file (a miss after the file changes), and stock `cargo test` / `nextest` fixture paths (`nightly/ts/tests/runtime.rs`, `ffi/tests/fixtures.rs`) across two worktrees.

## Hosts

- linux - unprivileged user and mount namespaces, `seccomp_unotify`, and `FICLONE`

## Related

- [Cut rust2 workflows over to vangod and vango-shim after fleet deployment](/quest/m0/vango-cache/rust2-cutover.md) - switches active `rust2` workflows off `mbx`
