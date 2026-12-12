# [M] Start rust2-pack with the rust2-std freeze and an oxc web ABI check

## Goal

Create the stable `ffi/pack/` (`rust2-pack`) library crate in the root workspace, plus a small `rust2-pack-std` binary, holding only code that takes over a live caller in the same PR:
- `ffi/release/std.py --release REF`'s freeze of `rust2-std`: `abi.txt` within the ABI number `REF` holds, and a newer patch's Rust API against `REF`'s crate on every cfg class by `cargo-semver-checks`.
- `package.py`'s web std package check against `REF`: its record under `REF`'s version, and an `oxc`-based backward-compatibility probe generator replacing `ffi/release/web_abi.mjs`, type-checked by `deno check`, which stays required. `@babel/parser` leaves `flake.nix`, `mise.windows.toml`, `mise.windows.lock`, and `sh/check-mise.py`.

Non-goals: the `TargetPackager` trait, `facts`/tag/release-pin validation, `previous`/`changes`, archive writing, `llvm-objcopy` hiding, size tables, and the `std.json` freeze of the per-language std packages, all owned by [rust2-pack-targets](/quest/m1/repo-restructure/rust2-pack-targets.md); `std.py`'s registry `check()`, which stays in a shrunken `std.py` for `std.yml`'s crate job until [verify-first-release-cut](/quest/m3/verify-first-release-cut.md); the `rust2-release` check hook's `--json` mode, owned by [release-multi-workspace](/quest/m2/release-multi-workspace.md); and porting `sh/frozen.py`, owned by [xtask](/quest/m1/repo-restructure/xtask.md).

## Plan

Decided 2026-12-11 (maintainer, `/quest-plan` and PR #1602 review in `rust2`):
- ✅ Port `ffi/release/package.py`, `ffi/release/std.py`, and `ffi/release/web_abi.mjs` into Rust (`ffi/pack/` library + per-target crates + a CLI binary package above the target crates), keeping only the small PEP 517 `backend.py` shim in Python.
- ✅ Decouple from [ffi-split](/quest/m1/ffi-split/README.md) so `ffi-split` and `rust2-pack-core` can proceed independently after workspace-flip.

Decided 2026-12-12 (maintainer, narrowing per the pre-start advice): this quest is about M and covers only code that takes over a live caller in the same PR (rejected: the 2026-12-11 L scope, which built the `TargetPackager` trait and the shared `package.py` primitives with no caller or implementor, and ported `std.py`'s registry mode, which duplicates `rust2-release` for a job due for deletion). The trait is extracted from the first real packager in [rust2-pack-targets](/quest/m1/repo-restructure/rust2-pack-targets.md), and `std.json`'s freeze lives there because it diffs packages the release ref's own per-language builders write.

Implementation:
- **`ffi/pack/` lib and `rust2-pack-std` bin**, acyclic: target crates will depend on `ffi/pack/`, never the reverse.
  - A git-ref crate reader (the commit check, a crate's directory at a ref by package name across moves, its committed files, and cargo's `GENERATED` files) public in the lib, so [xtask](/quest/m1/repo-restructure/xtask.md)'s `sh/frozen.py` port calls it rather than copying it.
  - The `rust2-std` freeze as a structured verdict (free, held at release's version, or a newer patch with its baseline) and a typed API break (dropped features or failed lints), which `rust2-pack-std crate --release REF` maps to errors. Failed lints are `cargo-semver-checks`' exit code 100, as `release/src/api.rs` reads them, not stdout scraping.
  - Port `test_std.py`'s `Released` and `Api` classes and its four `test_release_*` cases; the multi-target rustdoc tests keep their own slow lane, as `test_package_semver` is today.
- **Web check in Rust end to end**: `rust2-pack-std web --release REF` reads `REF`'s `std.json` and its `web.{d.ts,json}` record by `git show`, compares versions and ABI lines, generates probes with `oxc_parser` (pinned to `ffi/Cargo.toml`'s `oxc` version), and runs `deno check`. Delete `std_web_check`/`std_web_compatible` from `package.py` and port `test_package.py`'s three web cases, negatives included. Before deleting `web_abi.mjs`, prove byte parity of its probe text with the Rust generator's on `ffi/release/std/web.d.ts` and the test inputs, kept as fixtures.
- **Shrink `std.py`** to its registry `check()` and `test_std.py` to its `Check` class.
- **Dispatch**: add `ffi/pack/` to `sh/dispatch.sh`'s `package` scope and stable-workspace loads (which `sh/coverage.py` verifies), and run `rust2-pack-std` in `test_package_std`.

## Related

- [Port all 8 FFI target packagers to Rust and retire package.py](/quest/m1/repo-restructure/rust2-pack-targets.md) - extracts `TargetPackager` and the shared packaging primitives into `ffi/pack/` from the first packager
- [Extend rust2-release for multi-workspace repos and migrate rust2's crates](/quest/m2/release-multi-workspace.md) - adds the `--json` hook over this quest's structured verdict
- [Replace sub-justfiles and non-dispatch sh/* scripts with stable Rust xtask](/quest/m1/repo-restructure/xtask.md) - ports `sh/frozen.py` onto this quest's git-ref crate reader
