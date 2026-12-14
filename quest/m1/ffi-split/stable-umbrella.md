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
- **Target query recording (`RUST2_FFI_RECORD`):** keep `rust2-extract`'s existing `cargo metadata --filter-platform <target>` wrapper flow writing `Recorded { rustc, flags }` (`target.json`), invoked by stable `rust2-ffi` with `RUSTC_WORKSPACE_WRAPPER=<rust2-extract>`.
- **Extraction handoff (`RUST2_FFI_HANDOFF`):**
  - Stable `rust2-ffi` validates `rust2_c::abi::prefix(&facade.lib)` up front (replacing `Backend::refuses`) before invoking Cargo.
  - For each `--target` 1..N-1, `rust2-extract` stages single-target `Target` JSON as today (`RUST2_FFI_API`). On the final target (or `--census`), `rust2-extract` collects the facade, merges staged `--with` / multi-target APIs (`RUST2_FFI_MERGE`), and writes a small internal handoff JSON (`RUST2_FFI_HANDOFF`, never replacing or extending `api.json`) containing:
    - merged `target: rust2_ir::Target` (`rules: 0`, `names: None`),
    - `report: rust2_ir::report::Report` (add `serde::Serialize`/`Deserialize` to `ffi/ir/src/report.rs`, switching `Refusal::kind` and `Why::construct` from `&'static str` to `Cow<'static, str>` so existing static call sites stay unchanged),
    - compiler-only Cargo metadata fields (`features: Vec<String>` from `--cfg feature="..."` and `rust_version: Option<String>` from `CARGO_PKG_RUST_VERSION`), which `rust2-ffi` combines with the `Cargo { facade, patch, crates, .. }` it already computed from `cargo metadata` in process,
    - `has_errors: bool` (whether `rust2-extract` emitted collection or merge errors).
  - `RUST2_FFI_PATCH`, `RUST2_FFI_BASELINE`, `RUST2_FFI_REUSE`, `RUST2_FFI_OUT`, and `RUST2_FFI_CENSUS` leave `rust2-extract`'s environment; only `rust2-ffi` reads them.
- **Diagnostics with real spans and `--message-format=json`:**
  - `rust2-extract` continues emitting collection refusals, census `NOT_INFERRED` bugs, and multi-target merge diffs through `tcx.dcx()` during `cargo check` (preserving compiler macro callsites, unmapped mbx/vango source paths, and Cargo's JSON stream).
  - Even when `has_errors` is true, `rust2-extract` still writes the handoff JSON so stable `rust2-ffi` runs its non-writing checks (C name clashes, Swift/lent/gated-const refusals, `--baseline` structure checks) and reports every error in one run without writing export files, matching today's `ffi/src/export.rs`.
  - Stable `rust2-ffi` renders post-extraction `rust2_ir::Diagnostic`s by resolving `SourceSpan::location()` (`Location { root, file, lo, hi, len }`) against `[workspace_root, cargo_home]` (verifying file length and bounds, falling back to no span if missing/changed), computing 1-based line/column and source snippet, and formatting `error: rust2-ffi: ...` / `--> path:line:col` / `note: ...` / `= help: ...` (matching `ffi/tests/fixtures.rs`'s `diagnostics()` parser).
  - When Cargo args request `--message-format=json*` (`json`, `json-render-diagnostics`, `json-diagnostic-short`, `json-diagnostic-rendered-ansi`), stable `rust2-ffi` emits Cargo-schema `{"reason":"compiler-message", ...}` JSON lines on stdout (with resolved spans, children, and rendered text) and prints human stderr only when rendered diagnostics or non-JSON format is active.
- **`--baseline` and `--census`:**
  - `--baseline` runs entirely in stable `rust2-ffi` (`lock.rs`, `Output::check_baseline`, `baseline_names`), keeping `api.json` unchanged.
  - `--census` runs `rust2-extract` in census mode (emitting only `NOT_INFERRED` errors to `tcx.dcx()` and writing the handoff JSON), then stable `rust2-ffi` applies `lent_refusals` and `swift_refused`, computes `file:line:col` relative to `facade.dir` from `SourceSpan::location()` (per the 2026-12-05 decision in [ffi-split](/quest/m1/ffi-split/README.md)), and writes `<dir>/<package>.md`.
- **Mandatory runtime-specific WASI allowlist:**
  - Replace `nightly/extract/src/wasm.rs`'s `backend.host(target)` callback with explicit host metadata passed from `rust2-ffi` on every post-generation Web walk (`target`, display `name`, and the exact `wasi_snapshot_preview1` allowlist returned by `rust2_wasm::wasi()`).
  - Require the allowlist unconditionally in `rust2-extract` (fail loud if missing, empty, or malformed; keep zero hardcoded WASI function lists in `nightly/extract`), so mixed `rust2-extract`/`rust2-wasm` versions can never accept an import the emitted `rt.ts` runtime lacks.
  - Invoke `rust2-extract`'s post-generation WASI walk unconditionally from `rust2-ffi` whenever `web/index.ts` is generated (preserving `lacks` and `lacks_recursion` spans).

### Stable replacements for nightly APIs in `ffi/cli`

- **Nightly `rust2-driver`:** replace `ffi/src/cli.rs`'s `rust2_driver::cargo::*` imports with pure-stable Cargo/CLI orchestration (either sharing a stable crate/module with `nightly/driver/src/cargo.rs` parameterized by the helper executable path instead of `launch::exe()`, or placing the helper-parameterized `Check`/`Wrap`/`Args` runner in `ffi/cli`), using `rust2-driver-launch` (`Toolchain::resolve`, `Toolchain::env`, `sysroot::resolve`) to resolve the pinned nightly toolchain, library search paths (`LD_LIBRARY_PATH` / `DYLD_LIBRARY_PATH` / Windows `PATH`), `RUST2_CARGO_SHIM`, and `RUST2_SYSROOT` when invoking `rust2-extract`. Give `nightly/driver/launch/Cargo.toml` explicit `edition`/`license`/`repository`/`lints` (instead of inheriting from `nightly/Cargo.toml`, matching `ffi/c/Cargo.toml`) so root stable `ffi/cli` can depend on it by path without disturbing `nightly/`'s `ts-release` layout.
- **Host triple (`rust2_extract::host_tuple()`):** replace `rustc_session::config::host_tuple()` in `ffi/cli` by reading `host: <triple>` from `rustc -vV` on the resolved `rustc` (matching `ffi/tests/fixtures.rs`'s `host()`).
- **Windows file identity (`#![cfg_attr(windows, feature(windows_by_handle))]`):** replace unstable `MetadataExt::{volume_serial_number, file_index}` in `same_file()` with stable Win32 `GetFileInformationByHandle` (directly or via `same-file`), preserving hard-link and symlink identity for `--baseline` (`own_baseline`) and `runtime()` checks on Windows.

### Cached helper invalidation

- **`ffi/cli/src/reuse.rs`:** hash both `std::env::current_exe()` (`rust2-ffi`) and the resolved `rust2-extract` helper binary bytes into the reuse key so changing either binary invalidates reuse stamps.
- **`step/src/lib.rs` and fixture tests:** `step`'s `built()`/`launched()` currently hashes only `program` and a sibling `<stem>-driver` in the same `target` dir. Once `rust2-ffi` builds in root `target/` and invokes `rust2-extract` from `nightly/target/` (via `RUST2_EXTRACT` or sibling path), include the resolved `rust2-extract` binary in `export_reads` (or digest `RUST2_EXTRACT` / helper binaries in `step::Step`) and in `nightly/ts/tests/fixtures.rs`'s `prepare_flate()` so edits to `nightly/extract/` always invalidate cached `Step` stamps.
- Ensure `ffi/tests/fixtures.rs` and `nightly/ts/tests/fixtures.rs` build both stable `rust2-ffi` (`ffi/cli`) and nightly `rust2-extract` (`nightly/extract`) fresh once per test run via `Tests::once`, never reusing a stale helper binary.

### Workspace move, caller migration, and dispatch narrowing

- **Workspaces and manifests:**
  - Create `ffi/cli/` (`rust2-ffi`) in root `Cargo.toml` `members`, linking all stable generator libraries (`rust2-ir`, `rust2-c`, `rust2-cpp`, `rust2-swift`, `rust2-go`, `rust2-py`, `rust2-kt`, `rust2-js`, `rust2-wasm`, `rust2-node`), and move `ffi/tests` (`rust2-ffi-tests`) from `nightly/Cargo.toml` into root `Cargo.toml` (`workspace = "../.."`).
  - Remove `"../ffi"` and `"../ffi/tests"` from `nightly/Cargo.toml`, move `[profile.dev.package.loom]`, `[profile.dev.package.rust2-step]`, and `[workspace.metadata.cargo-shear] ignored-paths = ["**/ffi/tests/miri/*.rs"]` to root `Cargo.toml`, replace `"ffi"` with `"ffi/fixtures"` in root `Cargo.toml`'s `exclude` (so Cargo does not reject the standalone fixture workspace), and delete `ffi/Cargo.toml` and `ffi/src/`.
  - Update `every_refusal_has_help`'s `include_str!` paths in `ffi/cli/src/export.rs`.
  - Keep `ffi/fixtures` (`reject` uses `#![feature(pattern)]`) and nightly-only sanitizer/miri tests (`api_asan`, `api_tsan`, `api_miri`) explicitly targeting the pinned nightly toolchain while `rust2-ffi-tests` itself compiles and runs on stable.
- **Launcher (`xtask`, incorporating [PR #1808](https://github.com/kixel-ai/rust2/pull/1808)):**
  - Update `xtask/src/project.rs` so `just ffi check|lint|test|fix` builds and tests `rust2-ffi` and `rust2-ffi-tests` on `Toolchain::Stable` (keeping `ffi/fixtures` lint on nightly and checking/testing `rust2-extract` on `Toolchain::Nightly` under `driver` or `ffi`).
  - Update `xtask/src/ffi.rs` (`exporter`, `surface`, `stage`, `write`, `Task::Run`, and PR #1808's `Task::Fixtures` / `moq*` / `census` / `bench-*` recipes) and `xtask/src/ts.rs` (`flate`) to build `rust2-ffi` on `Toolchain::Stable`, build `rust2-extract` on `Toolchain::Nightly`, and pass `RUST2_EXTRACT` (with nightly toolchain/DLL `PATH` setup on Windows).
- **Release, workflow, flake, and benchmark callers:**
  - Update `ffi/release/package.py` (`rust2_ffi()` and its opt-level read) and `ffi/release/test_package.py` to build/run `rust2-ffi` from the root stable workspace with `RUST2_EXTRACT` pointing to the nightly `rust2-extract` build (`rust2-ffi --std` runs on stable without building `rust2-extract`).
  - Update `.github/workflows/bindings.yml` to build both stable `rust2-ffi` (repo root) and nightly `rust2-extract` (`rust2/nightly`), `.github/workflows/std.yml` to build only stable `rust2-ffi` at repo root for `--std`, and `.github/workflows/nightly.yml` (plus `ffi/tests/fixtures/corpus.rs`) for `target/tmp/rust2-ffi/corpus-*`.
  - Update `flake.nix`'s `packages.rust2-ffi` to build `rust2-ffi` on stable `toolchain` and `rust2-extract` on `tsToolchain`, installing `rust2-extract` beside `rust2-ffi` (and wrapping `RUST2_TOOLCHAIN` + `RUST2_SYSROOT`).
  - Update `bench/generation/run.py`, `bench/ffi/opt-level.sh`, `bench/ffi/tests_opt_level.py`, and `bench/build/vango-opt.sh` for the root stable workspace paths.
- **Dispatch and `interop` narrowing:**
  - Update `sh/dispatch.sh` and `sh/dispatch.test.py` to place `ffi/cli` and `ffi/tests` in root stable workspace loads (`stable_loads`), track `nightly/extract/` cleanly, and narrow `interop` from all of `ffi/` (previously forced by `ffi/Cargo.toml` sitting at `ffi/`) to the exact paths `interop` reads, derived from and verified by `sh/coverage.py interop` (and `sh/coverage.py ffi`).

## Required

- [Split JS/TS backends into stable rust2-js, rust2-wasm, and native rust2-node](/quest/m1/ffi-split/js-bindings.md) - extracts the final three language backends into stable libraries so `ffi/src/` holds only the umbrella CLI to move here

## Related

- [Finish the nightly FFI and release recipes in stable Rust](/quest/m3/repo-restructure/xtask.md) - [PR #1808](https://github.com/kixel-ai/rust2/pull/1808) moves nightly FFI recipes into `xtask/src/ffi.rs`, which this quest migrates onto stable `rust2-ffi` + nightly `rust2-extract`
- [Port all 8 FFI target packagers to Rust and retire package.py](/quest/m3/repo-restructure/rust2-pack-targets.md) - builds on the `ffi/cli/` package and stable `ffi/tests/` layout this quest lands
- [Port ffi/surface/surface.py to Rust and co-locate target surfaces](/quest/m3/repo-restructure/rust-surfaces.md) - wires `surface --check` through `ffi/cli/` after this quest lands
- [Retire rust2-ts's stock flate2 lowering and RUST2_TS_FLATE](/quest/m4/zlib/retire-flate2.md) - later deletes the `interop` module this quest narrows
