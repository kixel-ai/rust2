# [M] Kotlin's borrow interfaces work on Android API 24

## Goal

The api fixture's Kotlin runs on the API 24 emulator after R8, and an app that shrinks a generated binding cannot hit conflicting default methods.

## Plan

[The job](https://github.com/kixel-ai/rust2/actions/runs/50835384612/job/156893201498) passed on Dec 20 and fails since with `IncompatibleClassChangeError: Conflicting default method implementations long i7.a()`. [#2013](https://github.com/kixel-ai/rust2/pull/2013) added the `sealed interface` borrows in between and is the likely cause, not yet confirmed.

- Map `i7.a` back through R8's mapping file, and reproduce it with `just ffi android` on API 24. Check whether API 35 passes with the same dex.
- Fix the generated Kotlin rather than the test's R8 rules, since consumers shrink with their own. A class that inherits one getter from two borrow interfaces should override it itself.
- If R8 merges methods that do not conflict in the source, keep a reduced case and the narrowest rule in the generated `.pro` file.

## Hosts

- linux - the Android emulator
- x86_64 - KVM and the API 24 image
- nix - the Android shell
