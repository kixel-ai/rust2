# [M] rust2-ffi's Python fixtures pass on Windows

## Goal

`api_python`, `api_python_protocol`, `api_py_types`, `api_abi3t` and `api_free_threaded` pass in `just ffi test` on Windows, using the [pinned](/quest/m0/windows-checks/tools.md) interpreters, mypy and pyright. Each interpreter the Linux shell supplies by env var resolves, or the lane is a declared refusal naming the missing build.

## Plan

- The Linux shell supplies the 3.14t, 3.15t and 3.15 interpreters by env var. Point the same variables at the pinned Windows interpreters (python.org or `uv`-managed builds have free-threaded Windows variants), and don't add a lookup that falls back to another Python.
- The nightly's MSVC job already runs `just ffi test python` with `PYTHON=python`. Start from what it proves, and fix extension naming (`.pyd`, the abi3/abi3t tags), DLL search paths and path separators at their root in the exporter or the test.
- Measure each fixture's wall time on Windows against Linux's.

## Hosts

- windows - the Windows Python lanes.

## Required

- [ffi-harness](/quest/m0/windows-checks/ffi-harness.md) - a failed shared build must fail its waiters instead of hanging the run
