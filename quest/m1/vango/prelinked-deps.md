# [M] Cached third-party libdeps_3p.so for repeated dev links in vango

## Goal

On ELF Linux, `vango` links large single dev/test binaries that relink repeatedly (such as `moq-relay`) against a cached shared library of their third-party crates, cutting each relink's CPU, while the binaries behave exactly as statically linked ones.

## Plan

Split from single-binary test linking in [PR #1662](https://github.com/kixel-ai/rust2/pull/1662), whose linker trampoline already runs every Linux link `vango` drives.

- Pre-link third-party `.rlib`s via `cc -shared -Wl,--allow-shlib-undefined -Wl,--whole-archive <3p.rlib> -Wl,--no-whole-archive`.
- Key the prelink action on the **content hashes of its input `.rlib` artifacts, linker identity/version, and linker arguments** (standard `vango` action key, never `Cargo.lock` alone) so toolchain bumps, profile switches, and `RUSTFLAGS` changes never reuse a stale `.so`.
- Spike result on `moq-relay`: `1.67 CPU-s -> 0.52 CPU-s` (**-69% / 3.2x**, `0.92s -> 0.52s` wall, passing across `kio`, `moq-json`, `qmux`, and `moq-crypto`).
- Skip `libdeps_3p.so` for multi-target unified test binaries, where static single-binary linking already drops third-party link cost.

Differential case from [PR #1730](https://github.com/kixel-ai/rust2/pull/1730) on x86_64 Linux with rustc 1.98.1 and lld. Build this dependency with `rustc --crate-type=rlib dep.rs`:

```rust
pub fn value() -> u32 { 42 }
unsafe extern "C" { fn optional_native(); }
pub unsafe fn unused() { unsafe { optional_native() } }
```

A main calling only `println!("{}", dep::value())` with `--extern dep=libdep.rlib` prints 42. Build the shared library as above, then replace the rlib in rustc's link line with `-Wl,-Bdynamic /absolute/path/libdeps_3p.so -Wl,-Bstatic`. The executable link fails on `optional_native`. Adding `-Wl,--export-dynamic,--allow-shlib-undefined` to that link produces an executable that fails at startup on the same symbol. Keep this case in the differential tests.

## Hosts

- linux - `libdeps_3p.so` is an ELF shared library

## Waiting

- Maintainer: Whole-archive linking retains native references that a static executable discards. Which links should use the prelink cache?
  - Restrict the shared library to proven-safe dependency groups (Recommended) - keep uncertain groups static from the outset and measure how much of the moq-relay win remains.
  - Investigate a relocatable object instead - preserve final section garbage collection and standalone executables, but remeasure CPU because the final linker still processes relocations.
