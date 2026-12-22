# [L] Port the shared host build and C, Swift and Go packages

## Goal

Produce the same C/C++ archives, Swift XCFramework and Go proxy modules with Rust, including all host outputs needed by the remaining Python and Maven jobs.

## Plan

Decided 2026-12-19 (maintainer, /quest-run): ✅ Share the native build in `ffi/pack/`. Rejected eight `TargetPackager` implementations because they couple packaging dependencies to code generation and split work shared by several languages.

Decided 2026-12-19 (maintainer, /quest-run): ✅ Validate each increment on `bindings-test.yml` before retiring `package.py`. Rejected a single PR for the whole port so consumers can check the intermediate artifacts.

Decided 2026-12-22 (maintainer, /quest-import): ✅ Start only after both core-and-web and std-releases land. Rejected running this alongside std-releases.

- Move `api`, `export` and the complete `build` command in `bindings.yml` together. The same loop writes repaired Python wheels and JVM/Android native libraries. Port those producers here, including the wheel/JVM vendoring refusal. Leave sdist, Maven assembly and their consumers on Python. Preserve the output tree, variant-specific SBOMs, agreement digests, native transcripts and reproducible second checkout.
- Keep one linked workspace (junction on Windows), shared Cargo target directory where builds match, and one hidden Apple static library for Swift and Go. Preserve deployment floors, `llvm-objcopy` isolation, ABI exports and the two-archive link check. Keep host builds out of consumer jobs.
- Port the CMake and pkg-config consumers, Swift assembly, local SwiftPM resolution, privacy and transcript checks, and Go module assembly and consumption. Switch the matrix to the matching tool artifacts and retire `consume-swift.sh`. Migrate the `api`, `export` and `build` calls and `toml_value` import in `bench/ffi/release_lto.py` and its reproduction instructions.
- Compare exports, symbols and unpacked layouts with Python. Exercise shared and static links, Swift and Go consumers, and the remaining Python wheel consumer and Maven assembly on the API and MoQ matrices in `bindings-test.yml`.

## Required

- [Shared packaging and Web](/quest/m3/repo-restructure/rust2-pack-targets/core-and-web.md) - supplies the binary distribution, shared checks and archive writer
- [Std releases and freeze](/quest/m3/repo-restructure/rust2-pack-targets/std-releases.md) - supplies the Rust std packages and freeze

## Related

- [Split MoQ Go modules](/bench/ffi/multi-package.md#split-go-modules) - preserve the resulting module layout and limits
- [Release build time](/quest/m1/ffi-release-lto-time.md) - preserve the measured build sharing and benchmark
