# [M] Reduce Windows FFI fixture test time

## Goal

Find and remove the shared delay behind the Windows FFI fixture tests reported as slow by nextest. Preserve coverage and the existing slow-test threshold.

## Plan

On [PR 1719](https://github.com/kixel-ai/rust2/pull/1719), Windows `just ci` ran 259 FFI tests in 507 seconds, with 30 slow. Both `api_c` and `api_py_types` took 257 seconds. Trace their common prerequisites in `ffi/tests/fixtures.rs`, separating work from time waiting on shared builds or locks. Measure before and after on the same host, recording cache reuse and comparing the suite's elapsed time as well as the individual tests.

## Hosts

- windows - reproduce the fixture timings under mise.
