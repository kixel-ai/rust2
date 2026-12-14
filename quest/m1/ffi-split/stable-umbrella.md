# [L] Move rust2-ffi umbrella CLI and integration tests to stable

## Goal

Move the `rust2-ffi` umbrella CLI (`ffi/cli/`) and its integration tests (`ffi/tests/`, `rust2-ffi-tests`) together into the root stable workspace, turn `nightly/extract` (`rust2-extract`) into an internal nightly rustc-driver helper binary with a small concrete extraction and WASI-walk handoff, retire `ffi/Cargo.toml` and `ffi/src/`, migrate the `xtask` launcher, release scripts, workflows, flake, and benchmark callers, and narrow `sh/dispatch.sh` (including `interop` derived from real `sh/coverage.py interop` reads).

Non-goals: adding standalone per-language CLI executables (`rust2-ffi` remains the sole command), changing the `api.json` schema or invalidating existing baselines, porting `ffi/release/package.py` or `ffi/surface/surface.py` to Rust (owned by [rust2-pack-targets](/quest/m3/repo-restructure/rust2-pack-targets.md) and [rust-surfaces](/quest/m3/repo-restructure/rust-surfaces.md)), or changing any generated binding output.

## Plan

Decided 2026-12-13 (maintainer, `/quest-plan` in `rust2`):
- ✅ Separate moving the `rust2-ffi` command and `ffi/tests` to stable into this quest after [js-bindings](/quest/m1/ffi-split/js-bindings.md) lands all remaining stable backend crates (rejected: bundling backend extraction and the CLI/test workspace move into one PR).
- ✅ Only `rust2-ffi` is a command; no standalone per-language executables (rejected: standalone `rust2-wasm` or per-language CLIs).
- ✅ Keep `api.json` schema unchanged (`Target`, `Api`, `SourceSpan`, `Names` keep their exact on-disk format so existing baselines remain valid without re-export).

### Extraction and WASI-walk handoff (`nightly/extract` -> `ffi/cli`)

- Turn `nightly/extract` into a library plus a thin `rust2-extract` helper binary (`build = "../driver/rpath.rs"`, `extern crate rustc_driver;` so mbx caches the library while only the bin links rpath, matching `ffi/src/main.rs`). Delete the in-process `rust2_extract::Backend` trait.
- **Shared stable contract (`rust2_ir::extract`):** move the stable types and constants `ffi/cli` and `nightly/extract` both share out of nightly `rust2-extract` into a `rust2_ir::extract` module in `ffi/ir/` — `config` env names and `line()`, `leaf::FLAGS`, `Recorded`, the WASI allowlist env/struct (`wasm::env`), and the internal `Handoff` DTO — so stable `ffi/cli` imports nothing from `#![feature(rustc_private)]` `rust2-extract`.
- **Target query recording (`RUST2_FFI_RECORD`):** keep `rust2-extract`'s existing `cargo metadata --filter-platform <target>` wrapper flow writing `Recorded { rustc, flags }` (`target.json`), invoked by stable `rust2-ffi` with `RUSTC_WORKSPACE_WRAPPER=<rust2-extract>`.
- **Extraction handoff (`RUST2_FFI_HANDOFF` + `RUST2_FFI_MODE`):**
  - Stable `rust2-ffi` validates `rust2_c::abi::prefix(&facade.lib)` up front (replacing `Backend::refuses`) before invoking Cargo.
  - Select the helper's action explicitly via `RUST2_FFI_API=<path>` (for `--api` and `--target` 1..N-1 staging) or `RUST2_FFI_HANDOFF=<path>` paired with `RUST2_FFI_MODE=export|census`. `RUST2_FFI_PATCH`, `RUST2_FFI_BASELINE`, `RUST2_FFI_REUSE`, `RUST2_FFI_OUT`, and `RUST2_FFI_CENSUS` leave `rust2-extract`'s environment; only `rust2-ffi` reads them.
  - On the final target (or `--census`), `rust2-extract` collects the facade and merges staged `--with` / multi-target APIs (`RUST2_FFI_MERGE`). Only when the facade compiled without rustc errors and the merge succeeded (matching `nightly/extract/src/driver.rs:462-464, 519-522`), it writes the small internal handoff JSON (`RUST2_FFI_HANDOFF`, never replacing or extending `api.json`) containing:
    - merged `target: rust2_ir::Target` (`rules: 0`, `names: None`; already carries `target.features`),
    - an owned `ReportDto` carrying the collection `rust2_ir::report::Report` fields (keeping `Refusal::kind` and `Why::construct` as `&'static str` in `ffi/ir/src/report.rs` so `nightly/extract/src/collect.rs`'s match patterns and `every_refusal_has_help`'s token scan stay intact),
    - `has_errors: bool` (whether `rust2-extract` emitted collection refusals).
  - Stable `rust2-ffi` constructs `Cargo { facade, patch, crates, rust_version }` in process from `cargo metadata` (adding `rust_version: Option<String>` to its metadata `Package` struct) plus `handoff.target.features`.
  - If Cargo exits non-zero and no handoff file was written (facade compile error or failed multi-target merge), `rust2-ffi` exits non-zero immediately without running post-extraction checks. If the handoff file was written with `has_errors: true` (collection refusals on a valid merged `Target`), `rust2-ffi` still runs its non-writing validation checks (C name clashes, Swift/lent/gated-const refusals, `--baseline` structure checks) so every error shows in one run without writing export files, matching today's `ffi/src/export.rs`.
- **Diagnostics with real spans, `--message-format=json`, `--baseline`, and `--census`:**
  - `rust2-extract` continues emitting collection refusals, census `NOT_INFERRED` bugs, and multi-target merge diffs through `tcx.dcx()` during `cargo check` (preserving compiler macro callsites and unmapped mbx/vango source paths).
  - Unify post-extraction diagnostics (`rust2_ir::Diagnostic` for C name clashes, Swift/lent/gated-const refusals, and `--baseline` breaks) and `--census` span locations on one small stable `Location -> (path, line, col)` resolver handling both `root: Some(idx)` (against `[workspace_root, cargo_home]`) and `root: None` (absolute paths, as `moq`'s facade under `ffi/.work/moq-ffi` emits for `.work/moq` crates), verifying file length and bounds and relativizing against `cwd` / `facade.dir` for display. Emit plain rustc-format stderr (`error: rust2-ffi: ...` / `--> path:line:col` / `note: ...` / `= help: ...`, matching `ffi/tests/fixtures.rs:5868-5901`; post-extraction spans point at the macro callsite stored in `SourceSpan`).
  - **Fail loud on `--message-format=json*`:** reject `--message-format=json*` in Cargo args with a clear error (matching `nightly/driver/lite/src/cli.rs:94-95`), because no caller or test consumes JSON diagnostics from `rust2-ffi` and letting Cargo emit JSON while stable `rust2-ffi` prints plain stderr would silently corrupt JSON streams; avoid reimplementing a four-variant rustc JSON/ANSI renderer until a consumer asks for it.
  - `--baseline` runs entirely in stable `rust2-ffi` (`lock.rs`, `Output::check_baseline`, `baseline_names`), keeping `api.json` unchanged.
  - `--census` runs `rust2-extract` with `RUST2_FFI_MODE=census` (emitting only `NOT_INFERRED` errors to `tcx.dcx()` and writing the handoff JSON), then stable `rust2-ffi` applies `lent_refusals` and `swift_refused`, formats `file:line:col` via the shared `Location` resolver (per the 2026-12-05 decision in [ffi-split](/quest/m1/ffi-split/README.md)), and writes `<dir>/<package>.md`.
- **Mandatory runtime-specific WASI allowlist:**
  - Replace `nightly/extract/src/wasm.rs`'s `backend.host(target)` callback with explicit host metadata passed from `rust2-ffi` on every post-generation Web walk (`target`, display `name`, and the exact `wasi_snapshot_preview1` allowlist returned by `rust2_wasm::wasi()`).
  - Require the allowlist unconditionally in `rust2-extract` (fail loud if missing, empty, or malformed; keep zero hardcoded WASI function lists in `nightly/extract`), so mixed `rust2-extract`/`rust2-wasm` versions can never accept an import the emitted `rt.ts` runtime lacks.
  - Invoke `rust2-extract`'s post-generation WASI walk unconditionally from `rust2-ffi` whenever `web/index.ts` is generated (preserving `lacks` and `lacks_recursion` spans).

### Stable replacements for nightly APIs in `ffi/cli`

- **Nightly `rust2-driver`:** move the pure-stable `nightly/driver/src/cargo.rs` (`Check`, `Wrap`, `Args`, `Output`, `profile`, `target_dir`, `workspace_root`, plus the three wrapper env-var constants and `same_path` from `nightly/driver/src/rustc.rs`) into `rust2-driver-launch` (`nightly/driver/launch/`), parameterizing `Check` by the helper executable path (defaulting to `launch::exe()` for `nightly/driver` callers) and keeping `wasm::flags` (`-Zinline-mir=no` + `--sysroot` from `sysroot::resolve`) on stable. Give `nightly/driver/launch/Cargo.toml` explicit `edition`/`license`/`repository`/`lints` (matching `ffi/c/Cargo.toml`) so root stable `ffi/cli` depends on it by path without disturbing `nightly/`'s `ts-release` layout, and uses `Toolchain::resolve` / `Toolchain::env` for nightly library paths (`LD_LIBRARY_PATH` / `DYLD_LIBRARY_PATH` / Windows `PATH`), `RUST2_CARGO_SHIM`, and `RUST2_SYSROOT`.
- **Host triple (`rust2_extract::host_tuple()`):** replace `rustc_session::config::host_tuple()` in `ffi/cli` by reading `host: <triple>` from `rustc -vV` on the resolved `rustc` (matching `ffi/tests/fixtures.rs`'s `host()`).
- **Windows file identity (`#![cfg_attr(windows, feature(windows_by_handle))]`):** replace unstable `MetadataExt::{volume_serial_number, file_index}` in `same_file()` with stable Win32 `GetFileInformationByHandle` (directly or via `same-file`), preserving hard-link and symlink identity for `--baseline` (`own_baseline`) and `runtime()` checks on Windows.

### Cached helper invalidation

- **`ffi/cli/src/reuse.rs`:** hash both `std::env::current_exe()` (`rust2-ffi`) and the resolved `rust2-extract` helper binary bytes into the reuse key so changing either binary invalidates reuse stamps.
- **`step/src/lib.rs`:** digest `RUST2_EXTRACT` automatically inside `step::Step` alongside `<stem>-driver` (when present in the command's or inherited environment) so any edit to `nightly/extract/` invalidates cached `Step` stamps in both `ffi/tests/fixtures.rs` and `nightly/ts/tests/fixtures.rs` without threading manual `export_reads`.
- Ensure `ffi/tests/fixtures.rs` and `nightly/ts/tests/fixtures.rs` build both stable `rust2-ffi` (`ffi/cli`) and nightly `rust2-extract` (`nightly/extract`) fresh once per test run via `Tests::once`, never reusing a stale helper binary.

### Workspace move, caller migration, and dispatch narrowing

- **Workspaces and manifests:**
  - Create `ffi/cli/` (`rust2-ffi`) in root `Cargo.toml` `members`, linking all stable generator libraries (`rust2-ir`, `rust2-c`, `rust2-cpp`, `rust2-swift`, `rust2-go`, `rust2-py`, `rust2-kt`, `rust2-js`, `rust2-wasm`, `rust2-node`), and move `ffi/tests` (`rust2-ffi-tests`) from `nightly/Cargo.toml` into root `Cargo.toml` (`workspace = "../.."`).
  - Remove `"../ffi"` and `"../ffi/tests"` from `nightly/Cargo.toml`, move `[profile.dev.package.loom]` and `[workspace.metadata.cargo-shear] ignored-paths = ["**/ffi/tests/miri/*.rs"]` to root `Cargo.toml`, and **copy** `[profile.dev.package.rust2-step]` (`opt-level = 3`) into root `Cargo.toml` while **keeping** it in `nightly/Cargo.toml` (where `nightly/ts/tests` still depends on `rust2-step`). Replace `"ffi"` with `"ffi/fixtures"` in root `Cargo.toml`'s `exclude` (so Cargo does not reject the standalone fixture workspace), and delete `ffi/Cargo.toml` and `ffi/src/`.
  - Update `every_refusal_has_help`'s `include_str!` paths in `ffi/cli/src/export.rs`.
  - Keep `ffi/fixtures` (`reject` uses `#![feature(pattern)]`) and nightly-only sanitizer/miri tests (`api_asan`, `api_tsan`, `api_miri`) explicitly targeting the pinned nightly toolchain while `rust2-ffi-tests` itself compiles and runs on stable.
- **Launcher (`xtask`, incorporating [PR #1808](https://github.com/kixel-ai/rust2/pull/1808)):**
  - Update `xtask/src/project.rs` so `just ffi check|lint|test|fix` builds and tests `rust2-ffi` and `rust2-ffi-tests` on `Toolchain::Stable` (keeping `ffi/fixtures` lint on nightly and checking/testing `rust2-extract` on `Toolchain::Nightly` under `driver` or `ffi`).
  - Update `xtask/src/ffi.rs` (`exporter`, `surface`, `stage`, `write`, `Task::Run`, and PR #1808's `Task::Fixtures` / `moq*` / `census` / `BenchGo` / `BenchSwift` / `BenchNode` / `BenchStd` recipes) and `xtask/src/ts.rs` (`flate`) to build `rust2-ffi` on `Toolchain::Stable`, build `rust2-extract` on `Toolchain::Nightly`, and pass `RUST2_EXTRACT` (with nightly toolchain/DLL `PATH` setup on Windows).
- **Release, workflow, flake, and benchmark callers:**
  - Amending the 2026-12-11 path-only `package.py` note in [ffi-split](/quest/m1/ffi-split/README.md) by the narrowest change needed once `ffi/Cargo.toml` is retired: update `ffi/release/package.py`'s `rust2_ffi()` (and `ffi/release/test_package.py`) to build/run `rust2-ffi` from the root stable workspace (reading opt-level from root `Cargo.toml`) with `RUST2_EXTRACT` pointing to the nightly `rust2-extract` build (`rust2-ffi --std` runs on stable without building `rust2-extract`), leaving the rest of `package.py` to [rust2-pack-targets](/quest/m3/repo-restructure/rust2-pack-targets.md).
  - Update `.github/workflows/bindings.yml` to build both stable `rust2-ffi` (repo root) and nightly `rust2-extract` (`rust2/nightly`), `.github/workflows/std.yml` to build only stable `rust2-ffi` at repo root for `--std`, and `.github/workflows/nightly.yml` (plus `ffi/tests/fixtures/corpus.rs`) for `target/tmp/rust2-ffi/corpus-*`.
  - Update `flake.nix`'s `packages.rust2-ffi` to build `rust2-ffi` on stable `toolchain` and `rust2-extract` on `tsToolchain`, installing `rust2-extract` beside `rust2-ffi` (and wrapping `RUST2_TOOLCHAIN` + `RUST2_SYSROOT`).
  - Update `bench/generation/run.py`, `bench/ffi/*.sh` (`bench.sh`, `bench-program.sh`, `count.sh`, `simd128.sh`, `opt-level.sh` per [PR #1808](https://github.com/kixel-ai/rust2/pull/1808)), `bench/ffi/tests_opt_level.py`, and `bench/build/vango-opt.sh` for the root stable workspace paths + `RUST2_EXTRACT`.
- **Dispatch and `interop` narrowing:**
  - Update `sh/dispatch.sh` and `sh/dispatch.test.py` to place `ffi/cli` and `ffi/tests` in root stable workspace loads (`stable_loads`), track `nightly/extract/` cleanly, and narrow `interop` from all of `ffi/` (previously forced by `ffi/Cargo.toml` sitting at `ffi/`) to the exact paths `interop` reads, derived from and verified by `sh/coverage.py interop` (and `sh/coverage.py ffi`).

## Required

- [Split JS/TS backends into stable rust2-js, rust2-wasm, and native rust2-node](/quest/m1/ffi-split/js-bindings.md) - extracts the final three language backends into stable libraries so `ffi/src/` holds only the umbrella CLI to move here

## Related

- [Finish the nightly FFI and release recipes in stable Rust](/quest/m3/repo-restructure/xtask.md) - [PR #1808](https://github.com/kixel-ai/rust2/pull/1808) moves nightly FFI recipes into `xtask/src/ffi.rs` and `bench/ffi/*.sh`, which this quest migrates onto stable `rust2-ffi` + nightly `rust2-extract`
- [Port all 8 FFI target packagers to Rust and retire package.py](/quest/m3/repo-restructure/rust2-pack-targets.md) - builds on the `ffi/cli/` package and stable `ffi/tests/` layout this quest lands
- [Port ffi/surface/surface.py to Rust and co-locate target surfaces](/quest/m3/repo-restructure/rust-surfaces.md) - wires `surface --check` through `ffi/cli/` after this quest lands
- [Retire rust2-ts's stock flate2 lowering and RUST2_TS_FLATE](/quest/m4/zlib/retire-flate2.md) - later deletes the `interop` module this quest narrows
