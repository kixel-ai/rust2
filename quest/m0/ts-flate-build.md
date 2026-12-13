# [S] Prepare flate's FFI module outside its timed test

## Goal

The rust2-ts `flate` differential test spends its timeout on the comparison and translation,
with the wasm32-wasip1 export and release build already complete. Keep its current timeout.

## Plan

In [the differential prebuild PR](https://github.com/kixel-ai/rust2/pull/1710), nextest
reported `flate` SLOW at 79.7 s after the native differential modules were ready. Its
separate `flate_module` still builds rust2-ffi, exports the facade, and builds the web
binding inside nextest. Measure those steps separately, move the build to preparation,
and verify the cold and warm paths through the full and focused interop runs. Check mbx
reuse too. It reported unmapped build outputs under `nightly/ts/flate/target/rust2-ffi`.

## Related

- [Retire stock flate2 lowering](/quest/m4/zlib/retire-flate2.md) - eventually deletes `nightly/ts/flate` once `moq-net` switches to the new zlib crate/module

