# [M] rust2-ffi's Python fixtures pass on Windows

## Goal

`api_python`, `api_python_protocol`, `api_py_types`, `api_abi3t` and `api_free_threaded` pass in `just ffi test` on Windows, using `mise.windows.toml`'s pinned interpreters, mypy and pyright. Each interpreter the Linux shell supplies by env var resolves, or the lane is a declared refusal naming the missing build.

## Plan

- The Linux shell supplies the 3.14t, 3.15t and 3.15 interpreters by env var, and `mise.windows.toml` already sets the same variables to its pinned python-build-standalone builds. Don't add a lookup that falls back to another Python.
- npm's pyright has no native build, so Windows gets only `pyright.cmd`, and Rust's `Command` finds only an `.exe` by a bare name. `api_py_types`'s `Command::new("pyright")` therefore doesn't start there. Run it through `cmd /c`, or name the `.cmd` on Windows. mypy installs as `mypy.exe` and needs neither.
- The nightly's MSVC job already runs `just ffi test python` with `PYTHON=python`. Start from what it proves, and fix extension naming (`.pyd`, the abi3/abi3t tags), DLL search paths and path separators at their root in the exporter or the test.
- Measure each fixture's wall time on Windows against Linux's.

## Hosts

- windows - the Windows Python lanes.

## Required

- [ffi-harness](/quest/m0/windows-checks/ffi-harness.md) - a failed shared build must fail its waiters instead of hanging the run
