# [M] XZ-compress desktop JVM native libraries in the Maven JAR

## Goal

Desktop JVM native libraries bundled in `<crate>-<version>.jar` (`<prefix>/native/<target>/<file>.xz`) are XZ-compressed (cutting the 4 desktop libraries by ~30%, ~15 to 18 MB per `moq` Maven release) and decompressed on load by `rt.kt`'s `java.io.tmpdir` extraction path using `org.tukaani:xz`, while Android AARs stay ZIP-deflated with no `org.tukaani:xz` dependency.

## Plan

Android AARs must keep standard ZIP deflate for `jni/<abi>/*.so` so AGP and Play App Bundles can strip and split them. Desktop JVM JARs, however, already copy the host library from the JAR to a private directory under `java.io.tmpdir` before calling `System.load` (`ffi/README.md#kotlin`). Compressing those 4 libraries with XZ (storing the `.xz` entries in the JAR with `ZIP_STORED` so deflate does not waste space or time re-compressing them) cuts ~30% of the desktop JAR with zero runtime cost after the one-time load.

Decided 2026-11-28 (maintainer, `/quest-plan` in rust2): ✅ XZ-compress desktop JVM native libraries in the Maven JAR alongside CI size reporting (rejected: CI size reporting only; splitting per-platform desktop JVM artifacts, which does not lower Maven Central's monthly quota).

- Compress each desktop library in `maven()` (`ffi/release/package.py`) using Python's stdlib `lzma` (XZ format, deterministic settings so `reproduce: true` stays byte-for-byte identical) and write `<file>.xz` into the JAR with `ZIP_STORED`, updating `<prefix>/<prefix>.natives` accordingly.
- Declare `org.tukaani:xz` (newest stable version) as a runtime dependency on the **JVM** variants in Gradle Module Metadata (`jvmRuntimeElements` in `gradle_module()`) and in the POM (which Maven resolves for JVM, since Maven ignores `.module`), leaving the Android variants (`androidApiElements`, `androidRuntimeElements`) and AAR free of `org.tukaani:xz`.
- In `ffi/runtime/rt.kt`, decompress `.xz` entries through `org.tukaani.xz.XZInputStream` when loading from `<prefix>.natives` while keeping uncompressed entries working (so direct `System.loadLibrary` and local `just ffi bench` / Android builds stay unaffected and compile without `org.tukaani:xz`, e.g. by loading `org.tukaani.xz.XZInputStream` reflectively only when the `.natives` entry ends in `.xz`, failing loud with a clear message if the class is missing).
- Update `consume_jvm()` and `consume_android()` in `ffi/release/package.py` to verify that a Gradle JVM consumer resolves `org.tukaani:xz` from Central, extracts and loads the `.xz` library, and matches the native transcript, and that the Android consumer pulls no `org.tukaani:xz` dependency.
- Update `ffi/README.md`, `ffi/release/README.md`, and `ffi/release/test_package.py`.
