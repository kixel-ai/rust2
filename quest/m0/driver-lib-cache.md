# [S] Cache the drivers' compiles by moving their code into libraries

## Goal

Each kept driver crate (`rust2-ffi` and `rust2-ts`) keeps its code in a library with a shim `src/main.rs`, so mbx serves their compiles on Linux and only the sub-second final link of each binary still bypasses it on the sysroot rpath.

Non-goals: dropping or moving the rpath, modeling `-Wl,-rpath` in mbx, and splitting a driver into a launcher and a sibling driver.

## Plan

Each driver is a bin-only package whose `build = "../driver/rpath.rs"` (or `"../rpath.rs"`) emits `cargo::rustc-link-arg-bins=-Wl,-rpath,<sysroot>/lib`. On Linux, mbx leaves a rustc invocation carrying a link argument it does not model uncached (`not cacheable: unmodeled-link-argument`), and a bin-only package has one such invocation, which holds the whole crate. `mbx analyze` on `cargo build -p rust2-ffi -p rust2-ts -p rust2-lean -p rust2-pub` reported 44.6 s uncached on every build and worktree: `rust2-ffi` 27.3 s, `rust2-ts` 11.1 s, `rust2-lean` 3.8 s, and `rust2-pub` the rest ([#1549](https://github.com/kixel-ai/rust2/issues/1549)). `rust2-ffi`'s own `rustc -Ztime-passes` spends 0.25 s of 28.5 s linking ([#1550](https://github.com/kixel-ai/rust2/issues/1550)), so the link is not the cost.

`rustc-link-arg-bins` reaches only bin targets, so a library's compile carries no link argument and mbx keys it as it does `rust2-driver`'s.

Decided 2026-12-09 (maintainer, `/quest-import` on [#1549](https://github.com/kixel-ai/rust2/issues/1549)):

- ✅ Move the code into a library and leave the rpath as it is (rejected: modeling the rpath in mbx, since mbx 2.0.1 still rejects a Linux `-Wl,-rpath` on executables and GNU ld resolves transitive libraries through that directory, so the path alone is no safe cache key ([#1233](https://github.com/kixel-ai/rust2/issues/1233)); dropping the rpath in dev builds for `LD_LIBRARY_PATH`, which reverts [#1225](https://github.com/kixel-ai/rust2/pull/1225)'s direct launch and, on macOS, [#1142](https://github.com/kixel-ai/rust2/pull/1142), where a SIP-protected shell strips `DYLD_*`).
- A lib target in the same package or a sibling lib package is the implementer's call, per driver. A same-package lib links into that package's integration tests, which today only run the binary through `CARGO_BIN_EXE_*`: check that it costs them no rebuild or link time worth a sibling package, and that cargo-shear and the `[profile.dev.package.*]` tables in the root `Cargo.toml` still name the package holding the code.

Each `src/main.rs` shrinks to the entry point: `#![feature(rustc_private)]`, `extern crate rustc_driver;` so the binary links the compiler's dylib, and a call into the library. Whether the library also needs the `extern crate` is found by building it.

`rust2-ffi`'s reuse key hashes the running executable (`ffi/src/reuse.rs`), which still changes whenever the library does, so the fixtures' caches stay correct with no change.

Verify on Linux, where the bypass is: before and after, `mbx analyze` on `cargo build -p rust2-ffi -p rust2-ts` from an emptied target with a filled store (leaving `rust2-lean` and `rust2-pub` untouched for [delete-lean-and-pub](/quest/m0/delete-lean-and-pub.md)). After, each kept driver's library is a hit and the only `unmodeled-link-argument` bypasses left are those two binaries' links; record both reports and the uncached seconds in the PR. Run each binary directly with `LD_LIBRARY_PATH` unset to show the rpath still serves it.

## Hosts

- linux

## Related

- [#1549](https://github.com/kixel-ai/rust2/issues/1549) - the issue this quest tracks; `quest/m0/vango-cache/rust2-cutover.md` closes it
- [Shared driver launcher](/quest/m2/driver-launcher-sysroot.md) - drops `rpath.rs` for `rust2-ts` only, behind a thin launcher
- [Split rust2-ffi](/quest/m1/ffi-split/README.md) - moves `rust2-ffi`'s generators into stable library crates, which this quest's library then shrinks toward
- [Eliminate duplicate lib and bin test compilation](/quest/m2/vango-dedup-lib-test.md) - its dual-entry `bin` eligibility reads these crates' unit tests, which move into the libraries
