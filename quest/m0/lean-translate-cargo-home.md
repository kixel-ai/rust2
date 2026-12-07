# [XS] Isolate rust2-lean translate tests in a test-local CARGO_HOME

## Goal

Run `rust2-lean::translate`'s nested Cargo invocations with a test-local `CARGO_HOME`, so `just driver test` and `just ci` never flake on `.config/nextest.toml`'s 60-second timeout waiting on `~/.cargo/.package-cache` locks held by concurrent Cargo processes on a shared host. Non-goals: changing `rust2-lean`'s runtime behavior or raising nextest's global timeout.

## Plan

- All four crates under `driver/lean/tests/fixture/` (`fixture`, `fixture-dep`, `kio`, `moq-net`) use only path dependencies and have zero crates.io dependencies (`driver/lean/tests/fixture/Cargo.lock`).
- Follow the isolation pattern described in [pub-audit-cargo-home](/quest/m0/pub-audit-cargo-home.md) (and `ffi/release/package.py:2179`): in `driver/lean/tests/translate.rs`'s `run()` helper, set `CARGO_HOME` to a per-test directory under `CARGO_TARGET_TMPDIR` keyed on `name` (just as `CARGO_TARGET_DIR` uses `lean-{name}` at line 12, so parallel `translates` and `refuses` runs do not lock each other's `.package-cache`), leaving `RUSTUP_HOME` and `CARGO` untouched so toolchain discovery works on Linux, macOS, and Windows.
- Verify both `translates` and `refuses` resolve cleanly against an empty offline `CARGO_HOME` and pass while an unrelated Cargo process holds `~/.cargo/.package-cache` on the same host.

## Closes

- [#1465](https://github.com/kixel-ai/rust2/issues/1465)

## Related

- [Isolate rust2-pub audit fixture in a test-local CARGO_HOME](/quest/m0/pub-audit-cargo-home.md) - same shared `~/.cargo/.package-cache` lock contention in `driver/pub/tests/audit.rs`
