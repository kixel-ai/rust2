# [M] Compile the Kotlin an Android build sees in the merge gate

## Goal

A change that breaks how Android compiles the Kotlin binding fails `just ci` rather than the nightly: `rust2.std`'s Kotlin against `android.jar` with the packager's flags, and `ffi/tests/api.kt` against a 32-bit Android export. Non-goals: an emulator, the NDK, or R8 in the gate.

## Plan

Found by the 2026-12-11 nightly triage: [#1528](https://github.com/kixel-ai/rust2/pull/1528) passed the gate and broke two nightly jobs from 2026-12-08, both at a compile no device is needed for.

- `Binding packages / * / maven`: `kotlinc -Werror -no-jdk` against `android.jar`, which marks `System.getProperty` nullable where the JDK the gate compiles against does not, warned of `ffi/runtime/types.kt`'s `when` subjects.
- `Export to Kotlin on Android` (API 24, 32-bit): `api.kt` compared the binding's new `USize` with the `ULong?` stand-in `ffi/tests/fixtures.rs` declares for a target without `WORD`. The failed lane also kept the 16 KB lane and the bench after it from running.

Design, if the decision below takes it:

- The dev shell gains `android.jar` of `package.py`'s `ANDROID_COMPILE_SDK` as a fixed-output fetch of Google's platform archive (64 MB), exported as a path, and the nightly toolchain gains `i686-linux-android`, which the exporter checks the fixture against.
- One gate test runs `package.py`'s `std_kotlin_classes` on the runtime's sources, and another exports the api fixture for `i686-linux-android` and compiles `api.kt` with the stand-in, sharing that compile with `api_android`.
- Each test has its own prerequisite, so a host lacking one still runs the other: the runtime compile needs `android.jar`, and the `api.kt` compile, which runs against the host's JDK, needs only the Android target. `sh/dispatch.sh`'s `needs` takes a command on `PATH` or a host today, so it gains a form for an exported path, and a host without `android.jar` (Windows, until `mise.windows.toml` carries it) refuses the runtime compile by name.
- Record what the two compiles add to `just test --only=ffi` in the PR.

## Waiting

- Maintainer: The gate compiles Kotlin only against the JDK and for the host's 64-bit target, so #1528's two Android-only compile errors reached the nightly and stayed red for four days. Catching them before merge means the dev shell carries `android.jar` (a 64 MB fetch, under the Android SDK's license) and an `i686-linux-android` standard library, and every ffi gate run pays two more `kotlinc` compiles. Should the merge gate take that on?
  - Add both compiles to the gate (Recommended) - each break costs days of a red nightly and hides the lanes after it, against one fetch and two compiles a run
  - Add only the 32-bit `api.kt` compile - needs the extra target but no `android.jar`, and leaves the packager's `-no-jdk` compile to the nightly
  - Keep both nightly-only - no new dependency or gate time, and the next such break again lands on main
