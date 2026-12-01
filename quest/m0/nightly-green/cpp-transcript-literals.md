# [S] Spell the C++ transcript's integers at their types

## Goal

Nightly's "Export moq-net to C++ (MSVC)" compiles `api_cpp`'s generated transcript under
`-W4 -WX` at C++17, C++20, and C++23.

## Plan

Failing since 2026-11-20, every run
([job 142115467095](https://github.com/kixel-ai/rust2/actions/runs/46494457546/job/142115467095)):

```
MSVC\14.52.37025\include\tuple(135): error C2220: the following warning is treated as an error
MSVC\14.52.37025\include\tuple(135): warning C4244: 'initializing': conversion from '_Ty' to '_Ty', possible loss of data
  with [ _Ty=int ] and [ _Ty=uint8_t ]
...\cpp-transcript\transcript.hpp(722): note: see reference to ... 'std::tuple<uint8_t,uint16_t>::tuple<int,int,0>(_This2 &&,int &&)'
```

The first failing run (2026-11-20) hit the same warning through `std::vector<uint32_t>`'s
`emplace_back` of an `__int64`. `ffi/tests/fixtures/transcript/cpp.rs`, which
[#885](https://github.com/kixel-ai/rust2/pull/885) added that day, writes integer arguments
as bare literals, which a template forwards as `int` or `__int64` and narrows inside the
standard library, where GCC and Clang do not warn. The generator should spell each integer
at its element type wherever it lands in a template (a tuple, a container's `emplace`), so
the script stays warning-free on every compiler without a pragma or a looser flag.

Reproduce and validate with `just ffi test cpp` on Windows with MSVC from a developer prompt,
as the job sets it up; the gate's GCC and the nightly's Clang must stay clean too.
[#1146](https://github.com/kixel-ai/rust2/pull/1146) edits `transcript/cpp.rs` too: merge
after it if it lands first.

Culprit: [#885](https://github.com/kixel-ai/rust2/pull/885), which generated the C++ api
script from the transcript with untyped integer literals (found by check).

## Hosts

- windows - MSVC's warning is the failure
