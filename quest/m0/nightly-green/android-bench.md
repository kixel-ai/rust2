# [M] Finish the binding benchmark on the 2 GiB Android 9 emulator

## Goal

The scheduled API 28 benchmark completes one real round of every HotSpot and ART case and produces its own summary within 20 minutes using the 2 GiB x86_64 emulator without swap. The job publishes that summary alongside the API 35 results.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Compile once before both emulator runs. Both use x86_64 with an API 24 minimum, so rebuilding during each boot spends the device budget on identical host work.

Reproduce [the scheduled sequence](https://github.com/kixel-ai/rust2/actions/runs/49857539697/job/153633212950) in `.github/workflows/nightly.yml`, including `nix develop .#android --command just ffi bench-android 1` on API 28. Time host preparation, boot, transfer, HotSpot and ART separately. Record device memory pressure through the run. The last push left under two minutes and does not establish an ART stall.

Split host compilation from the adb setup and push in `bench/ffi/compile.sh`. Keep execution and reporting in `xtask/src/bench/ffi.rs`. Build the export, host and Android libraries, jar and dex together. Verify their identity and device ABI before reusing that same set on API 35 and 28. Preserve standalone runs that prepare for the attached device. Keep each run's raw results and report separate and fail on missing cases or a stale report.

Repeat the real workflow sequence with the current four cores, round counts, memory guard and deadline. Verify both summaries identify the right device and contain fresh rows. Change device execution only if the measurements identify remaining cost there.

## Hosts

- linux - the scheduled emulator runner
- x86_64 - KVM and the workflow's Android images
- nix - the Android benchmark shell

## Closes

- [#1983](https://github.com/kixel-ai/rust2/issues/1983)
