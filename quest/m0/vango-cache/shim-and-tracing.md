# [L] Drop-in vango-shim with linker depfiles, Linux mount canonicalization, and input tracing

## Goal

Ship `vango-shim` (`cargo`, `rustc`, `rustdoc`, `HOST_CC`/`HOST_CXX`, and `build.rs` wrapper backed by `vangod`) using verbatim semantic flag hashing, linker-reported native dependency files, and Linux unprivileged mount namespaces plus read tracing so all Cargo, Nix, `maturin`, `cargo-fuzz`, fused `clippy-driver`, and `rust2-*` driver builds cache cleanly on stock `rustc` with zero flag-allowlist bypasses and cross-worktree Linux incremental seeding.

Non-goals: replacing Cargo's build graph scheduler (owned by [graph-and-cache](/quest/m1/vango/graph-and-cache.md)), remote HTTP/2 or S3 transfer (owned by [remote-hub-and-s3](/quest/m0/vango-cache/remote-hub-and-s3.md)), or patching `rustc` (evaluated later in [the rustc fork ledger](/quest/m4/fork.md)).

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ Discover real inputs via verbatim flag hashing (stripping only a tiny benign denylist) + linker depfiles (`-Wl,--dependency-file` / `-Wl,-dependency_info` / `/llddeps`) + Linux unprivileged mount namespace (`/vango/ws`, `/vango/out/<unit>`) and read tracing, rather than maintaining a static flag allowlist (rejected: Linux-only tracing with macOS/Windows link bypasses; pure static flag modeling like `mbx`).
- ✅ Ship on stock `rustc` first (rejected: shipping a patched `rustc` toolchain from day one).
- ✅ Drop upstream-blocked `mbx` quests (`ffi-step-once-mbx`, `ts-mbx-deps`) and close their underlying issues directly through `vango-shim` (alongside `#1549`), while keeping `ci-setup-mbx`, `driver-mbx-shim`, and `mbx-nix-store` in `m0` as short-term band-aids until cutover.

Implementation:
- **Verbatim flag keying and unified warn-to-deny diagnostics:**
  - Hash all semantic `rustc`, linker, and `cc` flags verbatim into the action key instead of refusing unrecognized `-Z`, `-C`, or `-Wl,*` options, stripping only a small known-benign denylist (`-Wl,--threads=N`, `--color`, `--error-format`, `-j`, and warning-severity promotion flags `-D warnings` / `CARGO_BUILD_WARNINGS=deny`).
  - Capture raw JSON diagnostics inside every `ActionResult` and replay them with warn-to-deny promotion on hit so local warn runs and strict CI deny runs share one cache key; forward diagnostics and artifact notifications live on misses to preserve Cargo pipelining.
- **Native link caching via linker dependency files:**
  - Inject `-Wl,--dependency-file=<tmp>` for `rust-lld`, GNU `ld` (>= 2.35), and `mold` (Linux/WASM), `-Wl,-dependency_info,<tmp>` for Apple `ld64` (macOS, covering nixpkgs `apple-sdk`), and `/llddeps:<tmp>` (or MSVC dependency tracking) on Windows `lld-link`, hashing every reported `.a`, `.so`, `.tbd`, CRT object, linker script, and SDK file into the action's input set.
  - Caches host binaries, tests, proc macros, `cdylib`s, `-l` native links, `-Wl,-rpath,<nix-store>` (fixing all 4 `rust2` driver binaries), `-Wl,--threads=1`, and `cargo-fuzz`'s `-C passes=sancov-module` without a per-flag allowlist.
- **Clean wrapper chaining and nested Cargo:**
  - Support `RUSTC_WORKSPACE_WRAPPER` from env, config files, and CLI `--config build.rustc-workspace-wrapper=...` (fused `clippy-driver` + `cargo test`) as well as outer `RUSTC_WRAPPER` drivers (`rust2-ts`, `rust2-lean`, `rust2-ffi`), `maturin`, and nested `cargo` runs by routing unwrapped dependency compiles through `vangod` while keying wrapped workspace/selected compiles on the wrapper's digest.
- **Linux canonical mount namespace and input tracing (reused by `m1/vango/`):**
  - Provide a reusable execution module in `vango-cache` that spawns Linux `rustc`, `build.rs`, and `cc` actions inside an unprivileged user+mount namespace (`unshare(CLONE_NEWUSER | CLONE_NEWNS)`, ~0.2 ms, zero root) binding `<worktree> -> /vango/ws`, `<out> -> /vango/out/<stable-unit-id>`, and `<cargo-home> -> /vango/cargo`, capturing all written files in `/vango/out/<unit>` and tracing opened/stat'd/enumerated paths via a lightweight `LD_PRELOAD` interceptor (with `seccomp_unotify` fallback for static binaries). Remap `/vango/ws` back to real local checkout paths in stderr and JSON diagnostics (never leaking `${out_dir}` placeholders into `trybuild`).
  - Maintain a local CoW reflink (`FICLONE`) store of `main`-commit `-C incremental` seed directories so fresh Linux worktrees seed their first edit in milliseconds on stock `rustc`, alongside learned incremental switching (with cache lookup before compiling on reverts/rebases) on all OSes.
  - On macOS and Windows (where Linux mount namespaces are unavailable), use dep-info + linker depfiles + Cargo `rerun-if-changed`/`rerun-if-env-changed` + `--remap-path-prefix` / `-oso_prefix` / `-fdebug-prefix-map` and `ZERO_AR_DATE=1`, failing loud or bypassing only on genuinely untraceable non-Linux edge cases.
- **Verification:**
  - Differential and parity tests on Linux, macOS, and Windows covering: cold/warm cache hits across two distinct worktree paths, `-Wl,--threads=1`, `-Wl,-rpath,<nix-store>`, `-C passes=sancov-module`, `--config build.rustc-workspace-wrapper=clippy-driver`, `rust2-ts` cold dependency caching (`-Zub-checks=no`, `-Zmir-enable-passes`, `Wrap::All`), `build.rs` undeclared file reads on Linux, `trybuild` diagnostic paths, C/C++ `-sys` crates, and warn-vs-deny replay.

## Required

- [Persistent vangod local daemon, refcounted CAS, and in-flight dedup](/quest/m0/vango-cache/daemon-cas.md) - provides the local daemon IPC, refcounted CAS, and per-action input-set store

## Closes

- [#1250](https://github.com/kixel-ai/rust2/issues/1250)
- [#1446](https://github.com/kixel-ai/rust2/issues/1446)
- [#1549](https://github.com/kixel-ai/rust2/issues/1549)
