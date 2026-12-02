# [S] Build only the benchmark programs Valgrind will count

## Goal

`just ffi count` (both full nightly `valgrind.yml` runs and single-target Kixel Quest bisects) builds only the benchmark programs and native libraries that Valgrind will actually execute, while keeping `just ffi count compare <base>` compatible with older commits.

Non-goal: changing which languages or cases `just ffi count` measures.

## Plan

`just ffi count` (`ffi/justfile`) runs `swole --build "$just bench-build"` over `count_langs` (`rust c cpp moq-c python ts-node`). Today `bench-build` unconditionally compiles every benchmark target:

- `moq-export` runs two extra fat-LTO release builds for `--features kotlin` and `--features node` that `count` never uses.
- `bench-build` builds `rust2-ffi` in `--release` mode (only used by `bench-run`, never by `count`).
- `bench-build` compiles Swift (`swift-collections` + `swift-module -O` + `swiftc -O`, 81 to 89 s on desktop), Go, Dart (`dart analyze` + `dartaotruntime`), C#, Kotlin (`kotlinc`), and `node-bench`.
- On targeted bisects (`valgrind.yml` `--benchmarks`), `bench-build` still builds every language including `moq-web` (wasm32 fat-LTO), `python` fat-LTO, and `libmoq` even when counting a single language.

Guidance:

- Split `moq-export` and `bench-build` by requested target language(s) so `count` builds only the selected `count_langs` (and only the specific benchmark's language(s) when `--benchmarks` narrows the run).
- Apply the exact same language selection to both `bench-build` and `swole`'s `--program` list in `ffi/justfile`'s `count` recipe: the pinned `swole` runner launches every `--program` argument before filtering results, so narrowing `bench-build` without matching `--program` would fail trying to run unbuilt C or Python binaries during a single-language bisect.
- Pass the selection to `bench-build` via an environment variable rather than changing `--build`'s recipe name, so `just ffi count compare <base>` still succeeds when checking out older commits whose `ffi/justfile` ignores that variable.
- Verify both a full `just ffi count` and a narrow `--benchmarks` run skip unused builds and produce identical instruction counts.

## Closes

- [#1208](https://github.com/kixel-ai/rust2/issues/1208)

## Related

- [Keep macOS's moq-cpp export inside its nightly timeout](/quest/m0/nightly-green/macos-export-time.md) - also splits `moq-export` builds by language
