# [S] Keep the job count out of vango's build-script run keys

## Goal

Two `vango` builds of the same graph key each build-script run alike whatever parallelism each gets, so an edit to a workspace crate reruns only that crate and its dependents, never every build script and the C sources they compile.

## Plan

Found in [kixel-ai/rust2#1761](https://github.com/kixel-ai/rust2/pull/1761): the first moq run of [mono-bank.sh](/bench/build/mono-bank.sh), `bank` arm, reran 126 actions on `test-edit` (an edit to `rs/moq-net/src/lib.rs`) where every other arm, a repeat of the same two steps, and a second full run reran 44 to 45. The daemon's index showed every build-script run (63) stored again under a new action key with its `build.rs` input digest unchanged, and `aws-lc-sys`'s C compiles reran after them (46 CPU-s), taking the build from 1020G to 1445G instructions. `vango units --of test` printed the same 856 units before and after the edit.

`vango` keys a build-script run on every variable it gives the script (`Inputs::invocation` in `vango/crates/vango/src/cache.rs`, from `script_run` in `exec.rs`), `NUM_JOBS` included, which `rustc.rs` sets from the session's jobs, by default `available_parallelism` (`main.rs`). That follows the CPU affinity and cgroup quota the process starts with, so a change in either between runs, as on a shared host, would rekey every script at once; Cargo leaves `NUM_JOBS` out of its fingerprints. `vango-shim` already leaves it and `CARGO_MAKEFLAGS` out of its own script keys (`keyed_env` in `vango/crates/vango-shim/src/script.rs`).

- Leave `NUM_JOBS` out of `vango`'s script-run key, as `vango-shim` does, and check `cc` compile keys for the same.
- Test that two runs of one script with different `-j` share a key and the second is fresh.

## Hosts

- linux - reproduced only in the Linux build-speed benchmark
