# [M] C std_ref twins for borrows of non-Send objects through _homed twins

## Goal

C's `<fn>_ref` twins take and return borrows of objects that are not `Send`, through `_homed` twins that run on the value's home thread as the legacy `_homed` functions do, so `refable` no longer requires `Send`. Each is differentially tested against native Rust in `ffi/fixtures/api`, including a use on another thread failing as the legacy forms' does.

Non-goals: any non-C binding's surface (each migrates in [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md)), and the `Sync`-root alias race ([sync-root-aliases](/quest/m1/ffi-refs/sync-root-aliases.md)).

## Plan

Split out of the finished `references` quest by the maintainer's decision on [PR #1717](https://github.com/kixel-ai/rust2/pull/1717#issuecomment-7674029534). The design is rounds 2 to 4 of [ffi-refs](/quest/m1/ffi-refs/README.md): Rust's own `Send` decides, and a `!Send` value lives on its home thread through `_homed` dispatch.

- A `!Sync` referent already stays on its thread through `Ref::new_local`, and a borrow with no lender reuses one home node per thread, invalidated when that thread exits (round 4).
- Give a twin whose borrowed receiver, argument, or return is not `Send` a `_homed` twin of the same signature, as `ffi/README.md`'s Threads section gives the legacy form one, and lift `refable`'s `Send` requirement in `ffi/c/src/abi.rs`.
- Update `ffi/README.md` and the `surface/` snapshots.
