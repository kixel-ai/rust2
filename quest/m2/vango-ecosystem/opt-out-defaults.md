# [S] Flip vango check, test, warnings, fail-fast, and explain to opt-out defaults

## Goal

Make `vango`'s CLI defaults match AI-native opt-out ergonomics: run `clippy-driver` by default on `vango check` and `vango test` (opt-out `--no-clippy`, removing `vango clippy` and `--clippy`), deny warnings on workspace crates by default across `build`/`check`/`test` (opt-out `--allow-warnings`, removing `--deny-warnings`), run all failing test binaries by default in `vango test` (opt-out `--fail-fast`, removing `--no-fail-fast`), and drop the required `--last` flag from `vango explain`.

Non-goals: changing default-on local affected test selection (owned by [affected-default-and-verdict-cache](/quest/m1/vango/affected-default-and-verdict-cache.md)), making `--retries` non-zero by default, denying warnings on third-party dependencies (they keep `--cap-lints=allow`), or changing `vango test --mir` to invoke `clippy-driver`.

## Plan

Decided 2026-12-15 (maintainer, `/quest-plan` opt-in audit):
- ✅ Fold `clippy` into `vango check` and `vango test` by default with `--no-clippy` opt-out, removing the separate `vango clippy` subcommand and opt-in `--clippy` flags (rejected: keeping a separate `vango clippy` command; keeping `vango check --clippy` or `vango test --clippy` opt-in).
- ✅ Deny warnings on workspace crates by default across `vango build`, `vango check`, and `vango test` with `--allow-warnings` opt-out, removing `--deny-warnings` (rejected: keeping warnings allowed by default; dropping warning flags entirely).
- ✅ Run all failing test binaries by default in `vango test` with `--fail-fast` opt-out, removing `--no-fail-fast` (rejected: keeping fail-fast default).
- ✅ Drop required `--last` from `vango explain` so `vango explain` explains the most recent run directly (rejected: keeping `--last` required).

Implementation (`vango/crates/vango/`):
- **Default-on clippy (`main.rs`, `harness.rs`, `unit.rs`, `exec.rs`):**
  - Remove the `vango clippy` subcommand and opt-in `--clippy` flags on `check` and `test`.
  - Default `vango check` and native `vango test` to running `clippy-driver`, adding opt-out `--no-clippy` on both. Remove the internal `UnitCommand::Clippy` variant alongside the public subcommand, resolving `Config::lint_driver` once during session loading.
  - Auto-skip `clippy-driver` (printing a short note on stderr instead of erroring) when `--mir`, `--cross`, `--release`, or any release-inheriting profile is selected (`vango/crates/vango/src/main.rs:420-430`, where `clippy-driver` disables MIR optimizations), so `vango check --release` and `vango test --release` keep working without passing `--no-clippy`.
- **Default-on workspace warning denial (`main.rs`, `harness.rs`, `rustc.rs`):**
  - Enable workspace warning denial by default on `build`, `check`, and `test` (leaving `run`, `bench`, and `units` unaffected), adding `--allow-warnings` on `build`, `check`, and `test` while preserving `--cap-lints=allow` on third-party dependencies and respecting warn-to-deny replay on cached diagnostics.
  - Remove opt-in `--deny-warnings`.
- **Run-all test binaries by default (`main.rs`, `harness.rs`):**
  - Replace `--no-fail-fast` on `vango test` with opt-out `--fail-fast` so agents see every failing test binary in one run by default.
- **Direct `vango explain` (`main.rs`):**
  - Remove the required `--last` flag from `vango explain` so `vango explain [--json] [--target-dir ...] [--manifest-path ...]` inspects the most recent run directly.
- **Callers, docs, and tests:**
  - Update [vango/README.md](/vango/README.md), [bench/build/README.md](/bench/build/README.md), [bench/build/vango.sh](/bench/build/vango.sh), [bench/build/vango-affected.py](/bench/build/vango-affected.py), [bench/build/vango-opt.sh](/bench/build/vango-opt.sh), [vango/coverage-main.sh](/vango/coverage-main.sh), [bench/build/mir-vm.test.py](/bench/build/mir-vm.test.py), [quest/m2/vango-ecosystem/message-format.md](/quest/m2/vango-ecosystem/message-format.md), and `vango` unit/integration tests for all four CLI changes, including differential/CLI tests covering `--no-clippy`, release-profile automatic clippy skipping, `--allow-warnings`, `--fail-fast`, default warning failure on workspace crates (with third-party warnings still capped), default clippy diagnostics on `check` and `test`, and `vango explain` with no flags.

## Related

- [Unify vango and vango-shim into a drop-in cargo PATH shim](/quest/m1/vango/cargo-shim.md) - maps shimmed `cargo clippy` to `vango check` and passes `--allow-warnings` / `--no-clippy` for raw `cargo` invocations where Cargo expects them
- [Default vango test to affected selection and cache per-test verdicts](/quest/m1/vango/affected-default-and-verdict-cache.md) - companion opt-out default for local `vango test`
