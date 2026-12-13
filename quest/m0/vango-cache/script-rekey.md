# [M] Find what rekeyed every build-script run between two identical vango builds

## Goal

Two `vango test` runs of the same graph on one daemon key each build-script run alike, so an edit to a workspace crate reruns only that crate and its dependents, never every build script and the C sources they compile.

## Plan

Found in [kixel-ai/rust2#1761](https://github.com/kixel-ai/rust2/pull/1761): the first moq run of [mono-bank.sh](/bench/build/mono-bank.sh), `bank` arm, reran 126 actions on `test-edit` (an edit to `rs/moq-net/src/lib.rs`) where every other arm, a repeat of the same two steps, and a second full run reran 44 to 45. The daemon's index showed every build-script run (63, from `quote` to `aws-lc-rs`) stored again under a new action key with its `build.rs` input digest unchanged, so its invocation key changed. The runs are cheap, but `aws-lc-sys`'s `cc` compiles reran after it (46 CPU-s) along with its rlib, taking the build from 1020G to 1445G instructions. `vango units --of test` printed the same 856 units before and after the edit, and `NUM_JOBS` is unkeyed, so the change is in a keyed variable: `vango-shim`'s `keyed_env` keys `CARGO*`, `DEP_*`, `RUSTC*`, `OUT_DIR`, `PATH`, and `RUSTDOC` by location.

- Under `vango -v`, report on a build-script run's miss which keyed variables differ from the run of the same unit the daemon last stored, so the next occurrence names it.
- Rerun `mono-bank.sh moq` until it recurs, fix the variable's source or keying, and add a regression test that keys a script run twice across an unrelated edit.

## Hosts

- linux - reproduced only in the Linux build-speed benchmark
