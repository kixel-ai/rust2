# [L] Finish Python and Kotlin packaging and retire package.py

## Goal

Ship the sdist, Python consumer, JVM and Android packages and release workflow generator through Rust. Sign and upload Maven packages with the pinned `central.sh`. Remove `package.py`, `test_package.py` and `consume-swift.sh` once their replacements pass the full matrix.

## Plan

Decided 2026-12-19 (maintainer, /quest-run): ✅ Keep Python and Kotlin packaging modules in `ffi/pack/`. Rejected the eight-crate trait design to keep packaging dependencies and CI changes out of the code generators.

Decided 2026-12-19 (maintainer, /quest-run): ✅ Retire Python only after validating each slice on `bindings-test.yml`. Rejected a single PR switching all six languages together.

- Finish `bindings.yml` using the host build's wheels and libraries. Port sdist construction and installed-wheel checks. Keep the minimal PEP 517 `backend.py` with packaging under `ffi/release/`, embed it in sdists, retain its Python tests and cover its new path in package dispatch. Verify a wheel built from an unpacked sdist.
- Port Maven repository assembly, JVM JARs with XZ libraries, AARs, detached Android symbols, Gradle consumers and emulator checks. Keep `central.init.gradle.kts`. Replace the direct `kotlin_classes` import and stamp inputs in `api_kotlin_android_classes`. Move `ANDROID_COMPILE_SDK` to a shared input read by Rust and `nix/tools.nix` before deleting the file Nix reads. Check tool pins including XZ.
- Port `init` with the existing `ffi/release/release.yml` template, overwrite refusal and first-parent cut checks. Test generation from a separate consumer checkout with MoQ's options. Old pins keep their old workflow. Document regenerating the caller workflow and updating its builder pin together across publisher changes. Preserve attestations and publish Android symbols before Maven.
- Apply the std publisher decision to the `std.yml` Kotlin job and generated Maven job. Pass package data only after checks against protected records, and keep the minimal pinned `central.sh` for signing and upload. Neither path compiles in `environment: publish`. Test validate-and-drop, signing, partial-release retries and hosted-byte checks without real credentials.
- With the Rust paths active, record the full API and MoQ `bindings-test.yml` matrix before removing `package.py` and `test_package.py`. Transfer remaining regression cases to the package lane. Remove only retired release scripts from the `ffi/release/*.sh` lint glob, while retaining the pinned `central.sh`, and update the corresponding `xtask/src/main.rs` scan. Update dispatch tests, release docs and command examples. Verify the final tree with `just ci` and check for remaining executable callers.

## Required

- [Shared host build](/quest/m3/repo-restructure/rust2-pack-targets/native-targets.md) - supplies wheels, native libraries and the last native consumers needed to retire the scripts
