# [L] Port all 8 FFI target packagers to Rust and retire package.py

## Goal

Implement the 8 per-target binding and std packagers (`c`, `cpp`, `swift`, `go`, `py`, `kt`, `wasm`, `node`) in Rust inside each `ffi/<target>/` crate over the `ffi/pack/` (`rust2-pack`) library trait, wire the `rust2-pack` CLI binary above the target crates (such as in `ffi/cli/` or `ffi/pack-cli/`, avoiding any Cargo dependency cycle), migrate `.github/workflows/bindings.yml`, `.github/workflows/std.yml` (keeping `std.yml`'s crate job intact until [verify-first-release-cut](/quest/m3/verify-first-release-cut.md)), and `ffi/tests/fixtures.rs` (`package.py std --record`) onto the Rust CLI, and delete `ffi/release/package.py`, `ffi/release/test_package.py`, `ffi/release/central.sh`, and `ffi/release/consume-swift.sh` (keeping only the minimal PEP 517 `backend.py` shim in Python inside `ffi/py/`).

Non-goals: changing published package layouts, registry targets, or ABI contracts, or removing `std.yml`'s crate publishing job before [verify-first-release-cut](/quest/m3/verify-first-release-cut.md) completes.

## Plan

Decided 2026-12-11 (maintainer, `/quest-plan` and PR #1602 review in `rust2`):
- ✅ Decouple `ffi-split` from Rust packaging so `ffi-split` lands fast stable codegen/runtime crates first while applying only path-only updates to `ffi/release/package.py` as runtime files move, then plug all 8 Rust target packagers into the already-created `ffi/<target>/` crates here (rejected: gating `ffi-split` on `rust2-pack-core` and rewriting packagers inline with backend extraction).
- ✅ Keep `ffi/pack/` as a pure library crate defining the packager trait/core and place the `rust2-pack` CLI binary registering all target crates in a separate caller package above them (for example `ffi/cli/` or `ffi/pack-cli/`), avoiding a Cargo package cycle.

Moved here 2026-12-12 (maintainer, narrowing [rust2-pack-core](/quest/m1/repo-restructure/rust2-pack-core.md) to code with a live caller): extract the `TargetPackager` trait into `ffi/pack/` from the first real packager (such as `c`) rather than designing it ahead of any, together with the shared target-agnostic primitives its callers need: `facts` / tag / release-branch pin validation, GitHub release `api.json` baseline discovery (`previous`) and `changes.md` generation, deterministic archive writing, `llvm-objcopy` symbol hiding and dual-archive link verification, package size tables/limits, and the `std.json` freeze (`package.py std --check --release`), which diffs each language's std package against the one the release ref's own builder writes.

Implementation:
- Implement `TargetPackager` in each vertical FFI crate (`ffi/c`, `ffi/cpp`, `ffi/swift`, `ffi/go`, `ffi/py`, `ffi/kt`, `ffi/wasm`, `ffi/node`), moving the minimal PEP 517 `ffi/release/backend.py` shim into `ffi/py/`.
- Wire the `rust2-pack` CLI binary above the target crates (`ffi/cli/` or `ffi/pack-cli/`), exposing `rust2-pack <target>`, `rust2-pack std`, `rust2-pack init`, and `rust2-pack sizes`.
- Migrate every remaining caller in the same PR before deleting scripts: shrink `.github/workflows/bindings.yml` to a thin matrix caller over `rust2-pack`, switch `.github/workflows/std.yml`'s Web, Maven, Python, Swift, C/C++, and Go std jobs onto `rust2-pack std` (preserving `std.yml`'s crate job), and switch `ffi/tests/fixtures.rs` (`api_web_package` / `package.py std --record`) onto `rust2-pack std --record`.
- Delete `ffi/release/package.py`, `ffi/release/test_package.py`, `ffi/release/central.sh`, and `ffi/release/consume-swift.sh` once Rust integration tests cover every packaging, consumer, and freeze verdict.

## Required

- [Start rust2-pack with the rust2-std freeze and an oxc web ABI check](/quest/m1/repo-restructure/rust2-pack-core.md) - creates the `ffi/pack/` library this extends
- [Split JS/TS FFI backends into stable rust2-wasm and rust2-node over rust2-js](/quest/m1/ffi-split/js-bindings.md) - ensures all 8 `ffi/<target>/` crates exist before plugging packagers into them
