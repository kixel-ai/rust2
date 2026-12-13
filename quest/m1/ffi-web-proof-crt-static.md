# [S] Prove the web module by matching the target features cargo gives build scripts

## Goal

A `wasm32-wasip1` glue build under the profile and flags its export checked sets `cfg(rust2_ffi_proven)`, so the published web module makes its proven leaves leaf calls. Today none does: the check records `TARGET_FEATURE` from `rustc --print=cfg`, which lists `crt-static` on `wasm32-wasip1`, while cargo (stable 1.98.1, found in [#1647](https://github.com/kixel-ai/rust2/pull/1647)) gives the build script `CARGO_CFG_TARGET_FEATURE` without it, so the generated `build.rs` never matches. The fallback is safe, but every web call loses the leaf fast path.

## Plan

- Record the target features as cargo gives a build script them, rather than as `rustc --print=cfg` prints them, in `nightly/extract/src/driver.rs`'s `cfgs`: either probe cargo's view, or drop `crt-static` where cargo does, after confirming which targets cargo drops it on (check `x86_64-unknown-linux-musl` and `x86_64-pc-windows-msvc` too, where it is a real default).
- Add a fixture test that fails today: the api fixture's web glue, built as its export checked (and as `ffi/release/package.py web` builds it: `opt-level = "s"`, `-Ctarget-feature=+simd128`), emits `cargo::rustc-cfg=rust2_ffi_proven`.
- Rerun `bench/ffi/simd128.sh` and update `bench/ffi/simd128.md`'s wall times, which ran on the unproven module, whose every call takes the fallback.
