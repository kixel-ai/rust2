# [M] Cut vango-shim's remaining cold-build overhead

## Goal

A cold build through `vango-shim` takes no longer than one without it, measured by `bench/build/vango-shim.sh`.

## Plan

Found in [kixel-ai/rust2#1650](https://github.com/kixel-ai/rust2/pull/1650), which moved output uploads off Cargo's critical path. Over 12 alternating runs on a loaded 32-core host, cold through the shim still took a median 1.11x the uncached wall time (range 0.75x to 1.37x), down from 1.25x (0.95x to 1.32x, 7 runs) before it. Per compile, the shim still spends a median 7 ms before its lookup (rustc's `--print sysroot` probe and the compiler-identity hashing), 2 ms looking up, and 2 ms hashing inputs and having the daemon accept the result, against a 192 ms median rustc run. Each upload's median 19 ms now runs beside later compiles, with the daemon hashing and copying every output through the socket.
- Profile one cold build first, to split the remainder between the per-compile setup and the uploads' CPU contending with the compiles.
- Memoize the sysroot probe and compiler identity per compiler binary in the shim's state directory, keyed by its identity and change time, as file digests already are.
- Hand the daemon each output by descriptor on Unix, as restores already do, and have it reflink into the store and hash there, so no output crosses the socket. That replaces the detached uploader [kixel-ai/rust2#1650](https://github.com/kixel-ai/rust2/pull/1650) added: delete `vango-shim/src/background.rs` and the `Commit` `begin`/`finish` split on `Client` and `Producer`, keeping the daemon's in-flight count for `flush`.
