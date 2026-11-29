# [M] Strip DWARF from Android AARs and publish native symbols on GitHub Releases

## Goal

Android AAR libraries built by `ffi/release/package.py` ship stripped of debug info and non-exported symbols (cutting `moq`'s stand-in AAR from 152.7 MB to ~47 MB), while the unstripped libraries carrying `.debug_line` are packaged as a native debug symbols zip (`<crate>-<version>-android-symbols.zip`) in Google Play Console's layout and published as a GitHub Release asset with provenance attestation.

## Plan

Caused by [kixel-ai/rust2#950](https://github.com/kixel-ai/rust2/pull/950), which passed `line_tables()` (`debug = "line-tables-only"`, `strip = "none"`) to `android_library()` so AGP could extract `.dbg` files from the AAR for Play Console. On nightly `46160797506`, that inflated each Android `.so` in `moq-ffi-0.0.0.aar` from 38.5 MB raw (14.75 MB deflated) to 201.2 MB raw (49.8 MB deflated), adding ~105 MB of DWARF to the Maven Central bundle.

Decided 2026-11-28 (maintainer, `/quest-plan` in rust2): ✅ strip DWARF from the Android AAR and publish native symbols on the GitHub Release (rejected: strip without publishing symbols; keep line tables in the AAR). Swift's XCFramework keeps `line_tables()` because GitHub Releases permits 2 GiB assets and Apple apps require static-lib line tables to produce dSYMs on upload; React Native and Go already strip debug info.

- In `android_library()` (`ffi/release/package.py`): keep building with `line_tables(crate)` once so each target compiles once, save the unstripped `.so` (carrying `.debug_line`) for the symbols archive, and strip the copy placed into the AAR with the NDK's `llvm-strip` (dropping debug sections and local `.symtab` while keeping `.dynsym` for JNI, matching JVM JARs' `strip = "symbols"` and `moq`'s PR `#9900`).
- Package the unstripped Android libraries reproducibly into `<crate>-<version>-android-symbols.zip` in the layout Play Console accepts (`<abi>/lib<lib>.so.dbg` or `<abi>/lib<lib>.so`, verified against AGP's `BUNDLE-METADATA/com.android.tools.build.debugsymbols` / Play Console spec) and verify `.debug_line` is present in every ABI inside that zip.
- Update `android_check()` to verify the stripped AAR library aligns segments to 16 KB pages, needs no non-system library (no `libc++_shared.so`), and has no `.debug_*` sections; update `consume_android()` accordingly (the consumer app still shrinks with R8 and runs on the emulator, while the separate symbols archive is verified for `.debug_line` and `llvm-addr2line` / `ndk-stack` symbolication to a `.rs` line).
- Wire `<crate>-<version>-android-symbols.zip` into `.github/workflows/bindings.yml`, `ffi/release/release.yml` (`attest` and `github-release` jobs), `ffi/release/test_package.py`, and `ffi/release/README.md`.
- Keep `reproduce: true` checking byte-for-byte reproducibility of both the stripped AAR and the symbols zip.
