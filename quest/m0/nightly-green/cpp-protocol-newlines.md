# [XS] Write the C++ protocol driver's output in binary mode on Windows

## Goal

Nightly's "Export moq-net to C++ (MSVC)" passes `api_cpp_protocol`: the C++ protocol
driver's transcript ends each line as the model's does on Windows.

## Plan

Failing since 2026-11-20, every run
([job 142115467095](https://github.com/kixel-ai/rust2/actions/runs/46494457546/job/142115467095)):

```
script 0 (...\protocol-cpp\scripts\script-0.txt) differs from the model: every line matches, but not the last line's end
```

`ffi/tests/protocol.cpp` writes through stdout in Windows' text mode, which turns each `\n`
into `\r\n`; `ffi/tests/api.cpp` already calls `_setmode(_fileno(stdout), _O_BINARY)` for the
same reason, and `api.py` documents it for Python. The test started with
[#883](https://github.com/kixel-ai/rust2/pull/883), and the first nightly to run it failed.
Do the same in `protocol.cpp`'s `main`, and check the other languages' protocol drivers that
run on Windows (C, C#, Python) for the same gap; only C++ fails today.

Reproduce and validate with `just ffi test cpp` on Windows with MSVC, as the job runs it.

Culprit: [#883](https://github.com/kixel-ai/rust2/pull/883), which added the C++ protocol
driver without binary stdout on Windows (found by check).

## Hosts

- windows - only Windows' text mode rewrites line ends
