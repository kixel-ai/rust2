# [XS] Fail fast on mismatched release tags and foreign sdist targets

## Goal

Binding releases fail at `facts` (~30 s) when a git tag does not match `<name>-v<version>`, and Python sdist builds in `ffi/release/backend.py` reject any foreign OS, mobile/wasm ABI, or architecture/pointer-width mismatch before invoking Cargo.

Non-goal: changing the `<name>-v<version>` tag convention or adding cross-compiled Python wheel builds from sdists.

## Plan

Two late-failure gaps in `ffi/release/`:

1. **Mismatched release tag** (`ffi/release/release.yml:60-85`, `.github/workflows/bindings.yml:121-196`): `release.yml` validates `TAG != WANT` in the `tag` job only after the entire 11-host `bindings.yml` build and consumer matrix finishes (~2 hours wall clock), even though `facts` already computes `<name>-v<version>` via `package.py facts` at the start of the run.
   - Add an optional `tag` input (default `''`) to `.github/workflows/bindings.yml` and `--tag` to `ffi/release/package.py facts`. When non-empty, fail loudly in `facts` naming both the provided tag and `<name>-v<version>` before `api`, `build`, or `web` start.
   - Wire `tag: ${{ github.ref_type == 'tag' && github.ref_name || '' }}` in generated `ffi/release/release.yml`, keeping untagged rehearsals and custom callers unaffected.
   - Cover matching, mismatched, prerelease, and empty tags in `ffi/release/test_package.py`.
2. **Foreign sdist target** (`ffi/release/backend.py:156-249`): `pyproject.toml` lists all exported targets (including foreign desktop OSes, `android`, `ios`, and `wasm32-wasip1`), and `check_arch()` only rejects `x86_64` vs `aarch64` mismatches on 64-bit Python, skipping OS checks, mobile/wasm ABIs, and 32-bit Python while `platform_tag()` tags the wheel from the host Python.
   - Validate the full target triple against the host OS, ABI (rejecting `android`, `ios`, `wasm32`, etc.), and architecture/pointer width (including 32-bit Python) before invoking Cargo, and unit-test each mismatch class.

## Closes

- [#1183](https://github.com/kixel-ai/rust2/issues/1183)
- [#1194](https://github.com/kixel-ai/rust2/issues/1194)
