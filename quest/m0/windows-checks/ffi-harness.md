# [M] rust2-ffi's check, exports lane, C, and C++ pass on Windows, and a failed shared build fails its waiters

## Goal

On Windows, `just ffi lint`, rust2-ir's stable check, the `ffi_exports` lane (including `moq-c`), and `just ffi test`'s non-language tests and C and C++ fixtures all pass. When the build that several fixtures share fails, every fixture waiting on it fails at once with that build's error, on every host, instead of timing out. The surface check either runs on any host or is a declared refusal.

## Plan

- **Waiters hang.** In a full `just ffi test` on 2026-12-05, 18 `api_*` fixtures timed out together at 600 s, while `api_c` alone failed in 50 s with `cc is not on PATH`. The fixtures that share the api export or build keep waiting after the builder panics.
  - Make the builder's failure, or its exit without a result, reach every waiter, through a result file or a lock whose holder's death ends the wait. Look at `ffi/tests/fixtures.rs` and `ffi/tests/fixtures/step.rs`.
  - Prove it with a test that fails the shared build and expects every waiter to fail quickly. It is not Windows-specific, so it runs everywhere.
- **rust2-ir's stable check.** In `sh/dispatch.sh`, `check_ffi` checks `rustc -V`. On Windows that resolves through rustup to the root's nightly, so the check always refuses. Select the stable toolchain from `rust-toolchain-stable.toml` explicitly (`RUSTUP_TOOLCHAIN`, or `cargo +<version>`) where Nix isn't the source. Running `cargo clippy -p rust2-ir` that way passed here.
- **C compiler.** `moq-c` and the C fixtures call `cc`. On Windows, use the LLVM `clang` the host carries, or MSVC through `ffi/msvc.ps1`, which [#1259](https://github.com/kixel-ai/rust2/pull/1259) added for C++. Choose at setup by host, never as a runtime fallback.
- **C++.** Fix the MSVC ambiguity between `rs::fail` and `rs::detail::fail` in `rt.hpp` ([#1392](https://github.com/kixel-ai/rust2/issues/1392)). It fails `api_cpp` under `/WX` (C2220/C2668) and the nightly's MSVC job.
- **lock fixture.**
  - Its expected diagnostics use `/`, where Windows prints `ffi\fixtures\lock\src\lib.rs`. The exporter's diagnostics should name paths the way rustc does on the host, so build the expectation from the host's form.
  - Its "a hard-linked baseline the export would overwrite" case passed where it should fail; find the Windows hard-link semantics behind it.
  - A Kotlin transcript name collision (`UShortArrayException` and `kotlincollectionsListUShortException` for `vec_u16`) panicked in the same run. Check whether it is Windows-only.
- **Surface check.** Other agents regenerated the contract hashes by exporting for `x86_64-unknown-linux-gnu` from Windows. If `just ffi moq-c '' surface --check` with that explicit target matches the committed files byte for byte, drop the `uname -sm` gate in `test_ffi_exports` and `api_surface`'s Linux-only condition. Otherwise declare it a refusal through [dispatch](/quest/m0/windows-checks/dispatch.md).

## Hosts

- windows - the Windows lanes and C/C++ compilers.

## Required

- [dispatch](/quest/m0/windows-checks/dispatch.md) - the refusal mechanism and the jq `--binary` selector fix in `ffi/justfile`

## Closes

- [#1392](https://github.com/kixel-ai/rust2/issues/1392)

## Related

- [nightly-green](/quest/m0/nightly-green/README.md) - the nightly's MSVC job fails on the same C++ ambiguity
