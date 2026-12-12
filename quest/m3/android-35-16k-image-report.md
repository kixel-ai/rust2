# [XS] Report the Android API 35 x86_64 16 KB emulator image's heap corruption to Google

## Goal

Google's Android emulator issue tracker has a report that `system-images;android-35;google_apis_ps16k;x86_64` (`AE3A.240806.043`, ART apex `352090000`) corrupts a busy `dalvikvm`'s managed heap with no app native code loaded, so the image gets fixed for other users of 16 KB-page lanes. Non-goal: moving rust2's lane back to API 35; it runs on API 36's `google_apis_ps16k` image since [#1642](https://github.com/kixel-ai/rust2/pull/1642).

## Plan

Attach the managed-only reproducer from [#1642](https://github.com/kixel-ai/rust2/pull/1642)'s Evidence: a driver making the binding's managed `__Handle`s (nursery and cleanups, driven by reflection) while another thread loops `Runtime.gc()`, with no native library on the device, crashed 2 of 61 runs under CMC and 8 of 60 under `-Xgc:CC` there, against 0 of 180 on the 4 KB `google_apis` image of the same build and 0 on API 36 `google_apis_ps16k`. Include a tombstone (main in JIT-compiled `api._Native$__Ring.push` calling address 0, `rax` in zeroed `dalvik-main space`) and the KVM host, `-gpu off`, setup.

## Waiting

- Maintainer (PC): file the report on Google's issue tracker (outside the orgs agents may post to), with the reproducer above built from [#1642](https://github.com/kixel-ai/rust2/pull/1642)'s description; verify by the issue's URL, then delete this quest.

## Hosts

- linux - the reproducer runs on the x86_64 emulator under KVM.
