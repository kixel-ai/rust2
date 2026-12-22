# [S] Stop only the programs Vango built when they sleep

## Goal

Under strict `vango test` on Linux and macOS, a program Vango didn't build may wait on real time, so tests that run the JVM, Cargo or FFmpeg pass in the default suite. A program Vango built still stops when it sleeps, wherever it runs in the test's process tree. No flag, list or per-test setting controls this.

## Plan

Follow the [epic's decisions](/quest/m1/vango/strict-tests/README.md).

Vango's preload stops every process of a test that sleeps, and we can't put another project's program on a paused clock. Probed on 2026-12-22 on aarch64 Linux, these stop under strict Vango and pass with `--real-time`:

- stock Cargo, when a compile takes over about 500 ms
- `java`, `javac` and `kotlinc`
- `ffmpeg -re`, and GStreamer's command line with a synced sink

`swiftc` also waits on a timer, once past [a sandbox crash](/quest/m1/vango/strict-tests/vango-sandbox.md). The tests that need this are the ffi fixtures that run Kotlin on a JVM, the Vango, shim and release tests that compare with real Cargo, and in moq six `rs/moq-srt` tests against FFmpeg's libsrt and `ffmpeg_publishes_over_whip` in `rs/moq-webrtc`.

- **Preload** (`vango/crates/vango/preload/`): as it loads, decide whether Vango built the executable this process runs. If not, leave its clock, randomness and waits alone: with the clock still paused, a program that sleeps until a time never reaches it. The children it starts still load the preload and decide for themselves.
- **Verdicts**: never cache a verdict when a program Vango didn't build ran in the test. Take that from the traced `execve` calls rather than the preload, which a static program never loads.
- **Limits**: the 60 s limit covers these programs too.

Known weak spot: a test can hide a wait by running a command such as `sleep`. The maintainer accepted that, and the uncached verdict keeps its cost visible.

Test both sides: a program Vango built still stops when it sleeps, both as the test itself and when a program Vango didn't build starts it. `sleep 0.01` run from a test passes and leaves no cached verdict.
