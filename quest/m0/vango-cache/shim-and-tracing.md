# [L] Drop-in vango-shim with linker depfiles, Linux mount canonicalization, and input tracing

## Goal

Ship `vango-shim` (`cargo`, `rustc`, `rustdoc`, `HOST_CC`/`HOST_CXX`, and `build.rs` wrapper backed by `vangod`) using portable path normalization across all OSes, verbatim semantic flag hashing, linker-flavor-aware native dependency tracking, and Linux unprivileged mount namespaces plus read tracing so all Cargo, Nix, `maturin`, `cargo-fuzz`, fused `clippy-driver`, and `rust2-*` driver builds cache cleanly on stock `rustc` with zero flag-allowlist bypasses, intact Cargo/nextest runtime paths, and cross-worktree Linux incremental seeding.

Non-goals: replacing Cargo's build graph scheduler (owned by [graph-and-cache](/quest/m1/vango/graph-and-cache.md)), remote HTTP/2 or S3 transfer (owned by [remote-hub-and-s3](/quest/m0/vango-cache/remote-hub-and-s3.md)), switching `rust2` workflows off `mbx` before fleet deployment (owned by [rust2-cutover](/quest/m0/vango-cache/rust2-cutover.md)), or patching `rustc` (evaluated later in [the rustc fork ledger](/quest/m4/fork.md)).

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ Discover real inputs via verbatim flag hashing + linker depfiles + Linux unprivileged mount namespace and read tracing, rather than maintaining a static flag allowlist (rejected: Linux-only tracing with macOS/Windows link bypasses; pure static flag modeling like `mbx`).
- ✅ Ship on stock `rustc` first (rejected: shipping a patched `rustc` toolchain from day one).
- ✅ Drop upstream-blocked `mbx` quests (`ffi-step-once-mbx`, `ts-mbx-deps`) now while keeping `ci-setup-mbx`, `driver-mbx-shim`, and `mbx-nix-store` in `m0` as short-term band-aids until cutover (`#1250`, `#1446`, and `#1549` close in [rust2-cutover](/quest/m0/vango-cache/rust2-cutover.md) once active workflows switch off `mbx`).

Implementation:
- **Cross-OS path normalization, semantic flag keying, and post-compile diagnostic replay:**
  - Normalize path-valued arguments on **all** OSes (Linux, macOS, Windows) before hashing: rewrite workspace, target, `CARGO_HOME`, and toolchain/sysroot paths in `--out-dir`, `-L`, `-C incremental=`, `--remap-path-prefix`, and source paths to portable tokens (`$WS`, `$TARGET`, `$CARGO_HOME`, `$SYSROOT`), and key `--extern name=<path>` artifacts by content digest so cross-worktree hits work on macOS (`mini`/`kixtop`) and Windows too.
  - Hash all semantic `rustc`, linker, and `cc` flags verbatim into the action key instead of refusing unrecognized `-Z`, `-C`, or `-Wl,*` options. Strip only flags that cannot change command success or outputs: `--color`, `--error-format`, `-j`, and `-Wl,--threads=N` / `--threads=N` **only when** the resolved linker flavor is known to accept `--threads` (`lld` or `mold`, with linker flavor+version in the key so a cached `lld` link can never satisfy GNU `ld.bfd` or Apple `ld64`).
  - Keep `rustc` lint flags (`-D`, `-W`, `-A`, `--cap-lints`) that change `rustc`'s own evaluation or exit status inside the action key; share cached outputs across warn vs. deny policies only when promotion is applied post-compile (e.g., `CARGO_BUILD_WARNINGS=deny` or a wrapper `--deny-warnings` check using `vango-cache`'s diagnostic replay helper from [daemon-cas](/quest/m0/vango-cache/daemon-cas.md)), forwarding diagnostics and artifact notifications live on misses to preserve Cargo pipelining.
- **Native link caching selected by linker flavor and invocation mode:**
  - Detect both the resolved linker flavor and whether `rustc` invokes it through a C compiler driver or directly:
    - C compiler driver (`cc`/`clang`/`gcc`) invoking ELF `lld`, GNU `ld` (>= 2.35), or `mold`: pass `-Wl,--dependency-file=<tmp>`.
    - Direct ELF `rust-lld` invocation (no C driver): pass `--dependency-file=<tmp>` directly (never `-Wl,`).
    - Direct Wasm `rust-lld` (`-flavor wasm`, such as `wasm32-wasip1` release links, which rejects `--dependency-file`): collect linked input paths from `--trace` output (paired with Linux read tracing where available).
    - Apple `ld64` on macOS (covering nixpkgs `apple-sdk`): pass `-Wl,-dependency_info,<tmp>` through the driver (or `-dependency_info <tmp>` directly).
    - Windows MSVC (`link.exe` / COFF `lld-link`): do not assume `/llddeps:` (rejected by pinned COFF `lld-link`); track inputs via `/VERBOSE:LIB` or modeled MSVC toolset + Windows SDK + CRT archive hashing verified against the pinned Windows toolchain, bypassing cleanly only when an unknown linker flavor cannot report its inputs.
  - Hash every reported `.a`, `.so`, `.tbd`, CRT object, linker script, and SDK file into the action's input set so host binaries, tests, proc macros, `cdylib`s, `-l` native links, `-Wl,-rpath,<nix-store>`, `-Wl,--threads=1`, and `cargo-fuzz`'s `-C passes=sancov-module` cache without a per-flag allowlist.
- **Clean wrapper chaining and side-effecting translator callbacks:**
  - Support `RUSTC_WORKSPACE_WRAPPER` from env, config files, and CLI `--config build.rustc-workspace-wrapper=...` (fused `clippy-driver` + `cargo test`), `maturin`, and nested `cargo` runs cleanly.
  - For outer `RUSTC_WRAPPER` translator drivers (`rust2-ts` `Wrap::All`, `rust2-lean`, `rust2-ffi`, `rust2-pub`): cache unselected dependency compilations after the wrapper applies its configured sysroot/flags (keyed on the exact sysroot digest and flags), and **always run the wrapper's callback for the selected target crate** (including `rust2-ts`'s browser-root non-member path dependency) unless the cache explicitly captures and reproduces every requested `--out`/`--census` file and per-process driver marker.
- **Reusable Linux canonical mount namespace, input tracing, and Cargo runtime-path contract:**
  - Build a reusable Linux execution module and CoW reflink (`FICLONE`) `main`-commit incremental seed store in `vango-cache` (`unshare(CLONE_NEWUSER | CLONE_NEWNS)`, ~0.2 ms, zero root; isolated output-dir capture + lightweight `LD_PRELOAD` `openat`/`stat`/`readdir` tracer with `seccomp_unotify` fallback for static binaries), consumed directly by [seeded-incremental](/quest/m1/vango/seeded-incremental.md).
  - **Runtime-path contract under stock Cargo / nextest:** because stock `cargo test` and `nextest` execute binaries outside the shim's mount namespace and Cargo reads `.d` dep-info and `build.rs` directives on the host filesystem, `vango-shim` must always remap `.d` files, `cargo:rerun-if-changed=` / `cargo:rustc-link-search=` directives, and stderr/JSON diagnostics from `/vango/...` back to real host paths (never leaking `${out_dir}` placeholders into `trybuild`), and **keep `CARGO_MANIFEST_DIR` and runtime-embedded paths real whenever binaries will launch outside the namespace** (reserving `/vango/ws` `CARGO_MANIFEST_DIR` canonicalization for launchers that mirror the mount at runtime, such as `vango test` / `vango run` in [seeded-incremental](/quest/m1/vango/seeded-incremental.md)).
  - Use learned incremental reuse (with cache lookup before compiling on reverts/rebases) on all OSes, paired with Linux CoW reflink incremental seeding for crates compiled in the canonical mount namespace. On macOS and Windows, use dep-info + linker depfiles + Cargo `rerun-if-changed`/`rerun-if-env-changed` + `--remap-path-prefix` / `-oso_prefix` / `-fdebug-prefix-map` and `ZERO_AR_DATE=1`.
- **Verification:**
  - Differential and parity tests on Linux, macOS, and Windows covering: cold/warm cross-worktree hits on all three OSes, stock `cargo test` / `nextest` fixture paths (`ts/tests/runtime.rs`, `ffi/tests/fixtures.rs`, `driver/lean/tests/translate.rs`) and fresh Cargo `.d` checks, `-Wl,--threads=1` (and confirming a cached `lld` link does not satisfy `ld.bfd`), `-Wl,-rpath,<nix-store>`, `wasm32-wasip1` direct `rust-lld`, `-C passes=sancov-module`, `--config build.rustc-workspace-wrapper=clippy-driver`, `build.rs` undeclared reads on Linux, `trybuild` diagnostic paths, C/C++ `-sys` crates, warn-vs-deny replay (including `--cap-lints=warn`), and `#1250`'s full `rust2-ts` criteria (preserving wasm sysroot identity, running the translator callback on the browser root's non-member path dependency, byte-identical output and source maps, and invalidation when a dependency body, flag value, or sysroot changes).

## Required

- [Persistent vangod local daemon, refcounted CAS, and in-flight dedup](/quest/m0/vango-cache/daemon-cas.md) - provides the local daemon IPC, trust-isolated refcounted CAS, diagnostic replay helper, and per-action input-set store

## Related

- [Cut rust2 workflows over to vangod and vango-shim after fleet deployment](/quest/m0/vango-cache/rust2-cutover.md) - switches active `rust2` workflows off `mbx` and closes `#1250`, `#1446`, and `#1549`
