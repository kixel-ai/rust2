# [S] Shrink rust2-ffi binding packages

## Goal

Every `rust2-ffi` binding package (Maven JAR and AAR, Python wheels, Swift XCFramework, React Native npm tarball, Dart libraries, Go module, C archives, Node addon, and web package) ships measurably smaller native libraries without regressing binding throughput (`just ffi bench`), with `moq`'s stand-in Maven package well below UniFFI's ~84 MB (down from ~216 MB on nightly `46160797506`) and every package's size reported in CI.

Non-goals: `moq`-specific crate refactoring (`moq-net` state machines, `moq-ffi`'s facade curation, Android `MediaCodec` replacing OpenH264, `c++_static` for OpenH264, and the Sonatype monthly quota request), which belong in `moq-dev/moq`.

## Plan

Baseline on `rust2` nightly `46160797506` (`moq` stand-in, which omits `moq-video`/OpenH264/`moq-opus`/`moq-audio`):

| Package | Size | Notes |
| --- | ---: | --- |
| `moq-ffi-swift` | 285 MB | 4 Apple static libs with DWARF line tables (GitHub Releases, 2 GiB cap) |
| `moq-ffi-maven` | 214 MB | 62.6 MB JAR + 152.7 MB AAR (each Android `.so` is ~201 MB raw / ~50 MB deflated with DWARF; strips to 38.5 MB raw / 14.75 MB deflated) |
| `moq-ffi-react-native` | 201 MB | a 99.7 MB npm tarball (6 stripped static libs, about half of npm's ~200 MB cap) beside its unpacked copy |
| `moq-ffi-pub` (Dart) | 151 MB | 10 shared libs on GitHub Releases |
| `moq-ffi-go` | 123 MB | 8 stripped static libs (under Go's 500 MiB cap) |
| `moq-ffi-web` | 15.4 MB | `wasm32-wasip1`, built at `opt-level = "s"` |

For comparison, `moq` nightly `46184281161` ships UniFFI `kotlin-package` (with media crates and `libc++_shared`) at 91.4 MB (51.1 MB JAR + 39.8 MB AAR), and [moq-dev/moq#9900](https://github.com/moq-dev/moq/pull/9900) trims it to ~84 MB. Profiling `rust2`'s `jni/x86_64/libmoq.so` (28.47 MiB `.text`, 45,038 functions) found 8.15 MiB (28.6%) of generated glue (`moq::*` 5.24 MiB, `Java_*` 1.65 MiB, `moq_*` 1.26 MiB) and 13,831 exported dynamic symbols (6,485 `Java_*` plus ~7,346 unused C ABI exports).

Decided 2026-11-28 (maintainer, `/quest-plan` in rust2):

- ✅ Broaden the goal to all `rust2-ffi` binding packages (rejected: Kotlin/Maven only; drop). Shared glue, export, and linker wins help React Native (a 99.7 MB npm tarball), Python wheels, Swift, Go, Dart, C, and Node alongside Maven Central.
- ✅ Strip DWARF from Android AARs and publish native debug symbols as a GitHub Release asset (rejected: strip without publishing symbols; keep line tables in the AAR). Saves ~105 MB on Maven Central while keeping Play Console crash symbolication. Swift XCFramework keeps line tables because GitHub Releases allows 2 GiB assets and Apple apps need static-lib line tables to generate dSYMs.
- ✅ Omit C ABI exports (`moq_*`) in `kotlin`, `python`/`python-abi3t`, and `node` builds (rejected: keep additive features and add separate `*-only` features). Those bindings never call C ABI symbols dynamically.
- ✅ Take all three codegen/linker levers: ELF `-Wl,--icf=safe`, benchmarked `opt-level = "s"` on the generated glue crate, and a C-ABI/JNI glue codegen audit (rejected: ELF `--icf=safe` only; none). Every codegen change is gated on zero throughput regression in `just ffi bench`. Measured 2026-11-29 ([Glue size levers](/bench/ffi/README.md#glue-size-levers)): ICF folds nothing rustc's LTO left, a glue-only `opt-level` slows moq's own crates under fat LTO, and the codegen pass took only the Python glue's cold path out of line (3.4% of the CPython extension's code); the rest failed the gate.
- ✅ Add a CI size report across every binding package and XZ-compress desktop JVM native libraries in the Maven JAR (rejected: CI size report only; also split per-platform desktop JVM artifacts, which does not lower Maven Central's monthly quota).

Decided 2026-11-29 (maintainer, on [#1114](https://github.com/kixel-ai/rust2/pull/1114)):

- ✅ Keep only the cold-path move in the Python extension (rejected: take the full `rt::call` outlining). The full outlining saved 12.6% of the CPython extension's `.text` but cost every call that leaves the GIL about four instructions, failing the zero-regression gate.
- ✅ Finish the codegen-size quest with ICF and the glue-only opt level rejected by measurement (rejected: keep it open for a deeper C ABI codegen pass). What remains is moq's own crates and the inherent per-function C ABI bodies, with no further win measured.

Decided 2026-11-30 (maintainer, on [#1114](https://github.com/kixel-ai/rust2/pull/1114)):

- ✅ Keep this quest open, sized [S], as the end-to-end package-size verification now that its last child is done (rejected: close it in #1114 by running the nightly size check there).

Milestone: m1, because `moq` is waiting on `rust2-ffi` for its binding switch (`moq-dev/moq`'s `quest/m3/ffi-exporter.md`) and Maven releases already hit Central's monthly limit.

Remaining work: verify the end-to-end `moq-ffi` package sizes in a nightly `bindings-test.yml` run against the `46160797506` baseline above, and record the final numbers in the closing PR.
