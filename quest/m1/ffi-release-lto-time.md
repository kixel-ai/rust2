# [M] Measure and trim fat-LTO build time in the binding package matrix

## Goal

The `bindings.yml` wheel-host legs (`apple-darwin` and `windows`) have a measured breakdown of their fat-LTO builds and ship the worthwhile structural cuts so adding [moq-packages](/quest/m1/ffi-rs/moq-packages.md)'s `default` and `all` variants fits safely inside the 120-minute job timeout.

Non-goal: disabling LTO on shipped release libraries without measuring size and speed trade-offs first.

## Plan

`.github/workflows/bindings.yml:282-331` already notes that wheel hosts run 6 fat-LTO builds taking 85 to 92 minutes against the 120-minute cap (`apple-darwin` builds `abi3`, `abi3t`, `c_archive`, `APPLE_TARGETS` in `target-swift`, `dart_library`, and `jvm_library`, running `coexist()` twice; `windows` builds 5 MSVC artifacts in `SHARED_DIR` plus 1 GNU artifact in `target-go`). Once [moq-packages](/quest/m1/ffi-rs/moq-packages.md) ships both `default` and `all` native variants on dynamic targets, those legs will exceed 120 minutes unless trimmed.

Guidance:

- Measure each of the 6 builds on `apple-darwin` and `windows` separately, breaking out dependency compilation (`target-swift` / `target-go` vs `SHARED_DIR`) from the final fat-LTO link step.
- Check whether `cargo build` calls for `abi3`, `abi3t`, and `jvm_library` in `ffi/release/package.py` (`:2138`, `:3055`) are compiling or linking unnecessary crate types compared to `cargo rustc --crate-type cdylib`.
- Evaluate and ship the highest-leverage cuts supported by the measurements (for example: sharing or avoiding duplicate `target-swift`/`coexist()` work, avoiding extra crate types, or splitting Windows MSVC and GNU into parallel legs).
- Report before-and-after wall times on the real `bindings.yml` matrix.

## Closes

- [#1203](https://github.com/kixel-ai/rust2/issues/1203)

## Related

- [Split moq's bindings per crate](/quest/m1/ffi-rs/moq-packages.md) - adds `default` and `all` native variants on dynamic targets, directly increasing wheel-host build load
