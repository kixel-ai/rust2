# [S] Make the Android 16 KB-page lane pass reliably despite the API 35 x86_64 image's heap corruption

## Goal

The nightly `Export to Kotlin on Android` job's 16 KB-page step passes reliably while still running the api fixture's full Kotlin, `owned` included, on a kernel paging by 16 KB. Non-goals: skipping the 16 KB lane, weakening `owned`, or treating a retry as a pass.

## Plan

Decided 2026-12-07 (maintainer, `/quest-import` on [#1521](https://github.com/kixel-ai/rust2/issues/1521)): ✅ keep the 16 KB lane required rather than weakening `owned` or treating a warm retry as a pass.

Root cause, found in [#1642](https://github.com/kixel-ai/rust2/pull/1642) on a KVM Linux host: the `system-images;android-35;google_apis_ps16k;x86_64` image corrupts the managed heap of a busy `dalvikvm`, with no rust2 native code involved.

- `owned` crashed 2 of 150 fresh-push runs at `ca8ed97d` with fixed artifact hashes, both in `raced()`, where main calls `racedRound` while another thread loops `Runtime.gc()`: null `ArtMethod`s in nterp and in the collector's stack walk, not at VM exit.
- A driver looping `racedRound` with a collecting thread crashed 10 of 100 runs there (null class fields in the verifier, JIT code calling address 0), and 0 of 100 on the 4 KB `google_apis` API 35 image of the same build, `AE3A.240806.043`.
- With no native library on the device at all, a driver making the binding's `__Handle`s (its nursery and cleanups, all managed Kotlin) crashed 2 of 61 runs under the default CMC collector and 8 of 60 under `-Xgc:CC`, and 0 of 180 on the 4 KB image.
- On `system-images;android-36;google_apis_ps16k;x86_64` (`BE2A.250530.026.F3`, ART `360499999`, also `page_shift=14`) the same drivers crashed 0 of 100 and 0 of 60, `owned` 0 of 300 fresh-push runs, and the fixture passed.
- The API 35 image's kernel emulates 16 KB pages on 4 KB hardware (`page_shift=14`), which real 16 KB devices, arm64 with a 16 KB granule, do not; its ART apex is `352090000` against the 4 KB image's `350820300`.

The lane's runs now print the tombstone of a VM killed by a signal it was not meant to raise.

## Waiting

- Maintainer: Which image should the 16 KB-page lane run on, now that API 35's x86_64 16 KB image corrupts a busy VM's heap with no rust2 native code involved (2 of 61 runs of a managed-only driver, 0 of 180 on the 4 KB image)?
  - API 36 google_apis_ps16k x86_64 (Recommended) - still a kernel paging by 16 KB under the same emulator, newer kernel and ART, and 0 crashes in the PR's 460 runs there; the lane checks 16 KB loading and alignment as before
  - Keep API 35 and leave the lane red until Google fixes the image - keeps today's API level, but the nightly stays red for a defect outside rust2
  - An arm64 host with native 16 KB pages - the most faithful, but needs a KVM-capable arm64 runner this repository does not have
- Maintainer (action): report the API 35 x86_64 16 KB image's heap corruption to Google's Android emulator tracker, with the managed-only reproducer from [#1642](https://github.com/kixel-ai/rust2/pull/1642); verify by the issue's URL.

## Hosts

- linux - reproduce and verify on the Android x86_64 16 KB-page emulator under KVM.

## Closes

- [#1521](https://github.com/kixel-ai/rust2/issues/1521)
