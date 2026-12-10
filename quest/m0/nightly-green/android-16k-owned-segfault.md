# [M] Fix intermittent dalvikvm segfault in api owned on Android API 35 16 KB emulator

## Goal

Reproduce, root-cause, and fix the intermittent `dalvikvm` segfault in `ffi/tests/api.kt`'s `owned` case on the Android API 35 16 KB-page emulator (`system-images;android-35;google_apis_ps16k;x86_64`) so the nightly `Export to Kotlin on Android` job passes reliably. Non-goals: skipping the 16 KB lane or masking the crash with retries.

## Plan

Decided 2026-12-07 (maintainer, `/quest-import` on [#1521](https://github.com/kixel-ai/rust2/issues/1521)): ✅ track as a child quest under [nightly-green](/quest/m0/nightly-green/README.md), keeping the 16 KB lane required rather than weakening `owned` or treating a warm retry as a pass (rejected: closing untracked).

Failure evidence from scheduled Nightly run [47902752081](https://github.com/kixel-ai/rust2/actions/runs/47902752081) (`696f2e2d`, 2026-12-07):

- `dalvikvm -Xcheck:jni ... ApiKt 'owned'` exited with status 139 (SIGSEGV).
- Reproduced on a KVM Linux host on `google_apis_ps16k` x86_64 (`-gpu off`): 3 of 75 runs of `just ffi android` crashed after pushing fresh artifacts, while 100 repeated runs of `dalvikvm` against one already-pushed artifact set did not crash.
- Passing runs on 2026-12-05 (`c47ecf9d`) and 2026-12-06 (`55e6f0a9`) leave a 38-commit window (`55e6f0a9..696f2e2d`) to distinguish a new regression from a pre-existing flake.

Investigation and fix steps:

- Run the fresh-push reproduction loop on `google_apis_ps16k` at both `55e6f0a9` and `696f2e2d` (recording artifact hashes) to determine whether the crash is a regression in that window or pre-existing.
- Capture a tombstone, `logcat`, and symbolized native backtrace (plus narrow which sub-case in `ffi/tests/api.kt`'s `owned()`, such as `nudged`, `raced`, `nursed`, or `unwinds`, triggers it) to distinguish an ART/loader issue from a JNI or runtime memory-safety bug.
- Fix the root cause (or, if verified to be an upstream emulator/ART defect, document the evidence and land the proper mitigation) and re-run the fresh-push loop on `google_apis_ps16k` to verify the crash is gone.

## Hosts

- linux - reproduce and verify on the Android API 35 16 KB-page x86_64 emulator under KVM.

## Closes

- [#1521](https://github.com/kixel-ai/rust2/issues/1521)
