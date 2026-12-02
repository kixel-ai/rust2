# [M] Make binding release archives reproducible on Windows

## Goal

Native Windows builds and rebuilds produce byte-identical release archives from identical inputs, with the intended portable member metadata.

## Plan

Trace the C archive and sdist members through `ffi/release/package.py` and compare original and rebuilt member names, bytes, ownership and modes. Audit the digest and remap tests in `ffi/release/test_package.py` for host newline conversion, chmod semantics and path construction. Write distinct fixture bytes explicitly and check native remaps against native paths. Run the five reported assertions on Windows and exercise the same release suite on Unix.

## Hosts

- windows - verify the native Windows behavior.

## Closes

- [#1237](https://github.com/kixel-ai/rust2/issues/1237)
