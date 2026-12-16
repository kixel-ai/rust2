# [M] Unify vango and vango-shim into a drop-in cargo PATH shim

## Goal

Consolidate `vango-shim`'s `cargo` PATH shim into a single `vango shim` / `vango unshim` / `vango status` CLI (with `VANGO_SHIM_OFF=1` bypass) that routes eligible `cargo check`, `cargo build`, and `cargo test` invocations directly through `vango` — publishing root build outputs into `<target-dir>/<profile>/` for drop-in script compatibility — and transparently falls back to the next real `cargo` on `PATH` (preserving caller-selected compiler wrappers and `RUSTDOC`, or installing `vango-shim` when unset) on unsupported subcommands, flags, or workspace settings while recording fallback reasons in `VANGO_SUMMARY_DIR`.

Non-goals: sharing internal `deps/` artifacts or `-C metadata` between `vango` and fallback stock `cargo`; masking real compile, lint, or test failures behind fallback; reimplementing Cargo's version solver or `cargo publish`.

## Plan

Decided 2026-12-15 (maintainer, `/quest-plan`): ✅ unify `vango-shim`'s `cargo` mode with `vango` into one `vango shim` PATH wrapper intercepting `check`/`build`/`test` (with root output publishing into `<target-dir>/<profile>/` and transparent fallback to real `cargo` + `vango-shim`) (rejected: intercepting `check`/`test` only without `build`; maintaining a second standalone `cargo` shim separate from `vango-shim`; dropping).

- **Shim management (`vango shim`, `vango unshim`, `vango status`):**
  - Manage a single `cargo` shim on `PATH` across Linux, macOS, and Windows (plus `rustdoc` trampoline handling via the shared core), replacing the need to install `vango-shim` separately as `cargo`.
  - `vango status` reports whether the `cargo` shim is active, the underlying `cargo` binary it chains to, and daemon status; `vango unshim` removes the shim cleanly.
  - Setting `VANGO_SHIM_OFF=1` bypasses both `vango` and `vango-shim` and execs the next real `cargo` on `PATH` directly.
- **Direct routing and transparent preflight fallback:**
  - When invoked as `cargo`, inspect subcommand, CLI flags, Cargo config, and workspace support in preflight before starting any build or mutating outputs.
  - Route eligible `check`, `build`, `test`, `run`, `clippy`, and `bench` invocations directly to `vango` (mapping `cargo clippy` onto `vango check`, passing `--allow-warnings` / `--no-clippy` for raw `cargo` invocations where stock Cargo does not run clippy or deny warnings by default, and translating `cargo test` fail-fast parity with `--fail-fast` / dropping `--no-fail-fast`, once [opt-out-defaults](/quest/m2/vango-ecosystem/opt-out-defaults.md) lands).
  - Gate automatic `cargo test` routing on [test-parity](/quest/m1/vango/test-parity.md) so `moq` and `rust2` suites (including host-timer and child-process tests such as `ffi/tests/exit.rs`) pass under default `vango test` before shimmed `cargo test` takes over; preserve stock Cargo execution via preflight fallback for unsupported runners/configs and via `VANGO_SHIM_OFF=1` for suites whose host behavior Vango's sandbox/preload cannot reproduce.
  - On any unsupported subcommand, flag, Cargo config, multi-target build, caller-set `RUSTC_WRAPPER`/`CARGO_BUILD_RUSTC_WRAPPER`/`RUSTDOC`/`CARGO_BUILD_RUSTDOC`, or workspace refusal detected in preflight (separated from build/test errors via a dedicated internal refusal/fallback exit status), transparently `exec` the next real `cargo` on `PATH`. Preserve any caller-selected `RUSTC_WRAPPER`, `CARGO_BUILD_RUSTC_WRAPPER`, `RUSTDOC`, and `CARGO_BUILD_RUSTDOC` (so drivers such as `rust2-ts` and `rust2-pure` keep running untouched), installing `vango-shim` and the `rustdoc` trampoline only when those variables are unset or empty (matching `vango/crates/vango-exec/src/cargo.rs`).
  - Never fall back after a real compile, lint, or test failure; record every preflight fallback and its exact reason in `VANGO_SUMMARY_DIR` when set so unsupported patterns stay measurable and get burned down.
- **Root output-path parity for `cargo build`:**
  - When invoked through the `cargo` shim for `build`, reuse `vango`'s existing root-output publisher (`vango/crates/vango/src/exec.rs:1359`) targeting `<target-dir>/[<triple>/]<profile>/` via copy/reflink (never hardlinking, so in-place post-processing such as `strip target/debug/<bin>` cannot mutate `vango`'s cached output inode), and publish required prelinked Linux shared libraries alongside them via `vango/crates/vango/src/link/prelink.rs:181` so `$ORIGIN` run paths stay valid while `vango`'s internal `deps/` remain isolated under `<target-dir>/vango/`.
- **Verify:**
  - Add end-to-end tests covering: shimmed `cargo check`/`build`/`test` routing through `vango` (including executing `./target/debug/<bin>` and confirming in-place modification of that published binary does not alter `vango`'s cached output); unsupported subcommand/flag falling back transparently to real `cargo` + `vango-shim` and recording the fallback reason in `VANGO_SUMMARY_DIR`; caller-set `RUSTC_WRAPPER` and `RUSTDOC` surviving fallback untouched; real compile/test failure returning non-zero without falling back; `VANGO_SHIM_OFF=1` bypassing directly to real `cargo`; and `vango shim`/`status`/`unshim` lifecycle.

## Required

- [Verify Vango test parity and retire Swole test and nextest](/quest/m1/vango/test-parity.md) - ensures default `vango test` matches stock Cargo on `moq` and `rust2` (including host-timer and child-wait tests like `ffi/tests/exit.rs`) before automatic `cargo test` routing ships

## Related

- [Default vango test to affected selection and cache per-test verdicts](/quest/m1/vango/affected-default-and-verdict-cache.md) - agents invoking `cargo test` through `vango shim` automatically inherit default-on affected selection
- [Flip vango check, test, warnings, fail-fast, and explain to opt-out defaults](/quest/m2/vango-ecosystem/opt-out-defaults.md) - shimmed `cargo` preserves Cargo warning and non-clippy defaults while mapping `cargo clippy` to `vango check`
