# [S] Keep or remove the unreleased python-abi3t feature

## Goal

rust2-ffi's generated `python-abi3t` feature (PEP 803's free-threaded stable ABI) and its checks (`api_abi3t`, `api_free_threaded`, the ThreadSanitizer `abi3t` run, and the dev shell's `PYTHON_314T`/`PYTHON_315T`/`PYTHON_315` interpreters) either earn their test and maintenance cost or are removed, now that no release ships a `cp315-abi3t` wheel and the sdist's backend refuses a free-threaded CPython.

## Plan

- Keep: leave the feature and its checks, and document that only a caller building the extension itself gets `abi3t`.
- Remove: delete the feature from the exporter (`ffi/src/python.rs`, `ffi/src/glue.rs`, `ffi/runtime/python.rs`), its fixtures in `ffi/tests/fixtures.rs` and `ffi/tests/api.py`, its `ffi/README.md` sections, and the free-threaded interpreters from `flake.nix` and `mise.windows.toml`; a free-threaded CPython then refuses the `abi3` module at import as it does today before 3.15.

## Waiting

- Maintainer: Keep or remove rust2-ffi's `python-abi3t` feature, which no release ships after the release-extras trim?
  - Remove (Recommended) - its checks and free-threaded interpreters cost test time and dev-shell size for a build no package publishes
  - Keep - free-threaded callers who build the extension themselves keep a GIL-free module
