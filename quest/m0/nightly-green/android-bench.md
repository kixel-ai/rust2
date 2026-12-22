# [XS] Verify the nightly Android benchmark reports

## Goal

The scheduled API 28 benchmark completes one real round of every HotSpot and ART case and produces its own summary within 20 minutes on the 2 GiB x86_64 emulator without swap. The job publishes that summary alongside the API 35 results.

## Plan

[PR #2051](https://github.com/kixel-ai/rust2/pull/2051) split host preparation from device setup. The job builds one bundle before both benchmark emulators start and reuses it on API 35 and API 28. Only verification on the scheduled nightly run after merge remains.

Check that both emulator steps pass with the current four cores, round counts, memory guard and deadline. Verify that each summary identifies the right device and contains fresh, complete rows for every case. Check device memory pressure and time host preparation, boot, transfer, HotSpot and ART separately. Change device execution only if measurements identify remaining cost there.

## Hosts

- linux - the scheduled emulator runner
- x86_64 - KVM and the workflow's Android images
- nix - the Android benchmark shell

## Closes

- [#1983](https://github.com/kixel-ai/rust2/issues/1983)
