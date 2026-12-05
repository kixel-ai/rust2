# [M] rust2-ffi's check, exports lane, C, and C++ pass on Windows, and a failed shared build fails its waiters

## Goal

On Windows, `just ffi lint`, rust2-ir's stable check, the `ffi_exports` lane (including `moq-c`), and `just ffi test`'s non-language tests and C and C++ fixtures all pass. When the build that several fixtures share fails, every fixture waiting on it fails at once with that build's error, on every host, instead of timing out. The surface check either runs on any host or is a declared refusal.

## Plan

- **Waiters time out.** In a full `just ffi test` on 2026-12-05, 18 `api_*` fixtures timed out together at 600 s, while `api_c` alone failed in 50 s with `cc is not on PATH`.
  - When a shared initializer panics, the per-run lock releases and the once-cell stays empty, so each waiting fixture retries the same failing build in turn. The missing `cc` comes later, in the C-only link step after `api()` returns.
  - Confirm where the full run stalls. Cache a shared build's failure under the existing per-run lock, so every waiter fails at once with that error, rather than adding another lock.
  - Prove it with a test that fails the shared build and expects every waiter to fail quickly. It isn't Windows-specific, so it runs everywhere.
- **rust2-ir's stable check.** In `sh/dispatch.sh`, `check_ffi` checks `rustc -V`. On Windows that resolves through rustup to the root's nightly, so the check always refuses. Select the stable toolchain from `rust-toolchain-stable.toml` explicitly (`RUSTUP_TOOLCHAIN`, or `cargo +<version>`) where Nix isn't the source. Running `cargo clippy -p rust2-ir` that way passed here.
- **C compiler.** `moq-c` and the C fixtures call `cc`. On Windows, use the LLVM `clang` the host carries, or MSVC through `ffi/msvc.ps1`, which [#1259](https://github.com/kixel-ai/rust2/pull/1259) added for C++. Choose at setup by host, never as a runtime fallback.
- **C++.** Fix the MSVC ambiguity between `rs::fail` and `rs::detail::fail` in `rt.hpp` ([#1392](https://github.com/kixel-ai/rust2/issues/1392)). It fails `api_cpp` under `/WX` (C2220/C2668) and the nightly's MSVC job.
- **lock fixture.**
  - Its expected diagnostics use `/`, where Windows prints `ffi\fixtures\lock\src\lib.rs`. The exporter's diagnostics should name paths the way rustc does on the host, so build the expectation from the host's form.
  - Its "a hard-linked baseline the export would overwrite" case passed where it should fail; find the Windows hard-link semantics behind it.
  - A Kotlin transcript name collision (`UShortArrayException` and `kotlincollectionsListUShortException` for `vec_u16`) panicked in the same run. Check whether it is Windows-only.
- **Surface check.** Other agents regenerated the contract hashes by exporting for `x86_64-unknown-linux-gnu` from Windows. There are two snapshots, and each must be verified before its guard comes off:
  - moq's surface files, by an explicit Linux-target export from Windows compared byte for byte, which lets `test_ffi_exports` drop its `uname -sm` gate;
  - `api_surface`, which compares the api fixture's host-plus-WASM export with its own committed snapshot, so it needs its own Linux-target export or stays Linux-only.
  Whatever stays host-bound is a declared refusal through [dispatch](/quest/m0/windows-checks/dispatch.md) on every host but x86_64 Linux.

## Hosts

- windows - the Windows lanes and C/C++ compilers.

## Required

- [dispatch](/quest/m0/windows-checks/dispatch.md) - the refusal mechanism and the jq `--binary` selector fix in `ffi/justfile`

## Closes

- [#1392](https://github.com/kixel-ai/rust2/issues/1392)

## Related

- [nightly-green](/quest/m0/nightly-green/README.md) - the nightly's MSVC job fails on the same C++ ambiguity
