# [M] Bring rust2's release checks to about 20 minutes

## Goal

`release-checks.yml` ([release checks](/quest/m0/release-checks.md)) finishes in about 20
minutes of wall time on a warm cache, measured before and after. This is an aim, not a hard
gate: where a check cannot get there, record its measured floor and why.

## Plan

Decided by the maintainer on 2026-12-01: ✅ aim at about 20 minutes on our self-hosted
runners with aggressive caching, shard long suites, keep slow signal-only work out, and avoid
emulation (rejected: a hard 20-minute gate; running the full nightly unchanged).

Measured on the scheduled Nightly [46494457546](https://github.com/kixel-ai/rust2/actions/runs/46494457546)
(2026-11-30, GitHub-hosted, cold): 151 jobs, 1,380 job-minutes, 2 h 30 min wall. The
release-check suites' longest jobs, in minutes:

| Job | Runner | Minutes |
|---|---|---|
| Binding packages, moq stand-in build (apple-darwin) | macos-26 | 89 |
| Export moq-net to C (export about 37, protocol 11, census) | ubuntu-24.04-arm | 79 |
| Binding packages, moq stand-in build (windows) | windows-latest | 71 |
| Export moq-net to C++ (Apple Clang; its export step 54) | macos-latest | 69 |
| Binding packages, moq stand-in build (darwin-x64, dropped below) | macos-15-intel | 58 |
| Binding packages, moq stand-in build (linux-arm64 / linux-x64) | ubuntu-24.04-arm / ubuntu-24.04 | 46 / 42 |
| Gate (`just gate`, cold Nix and cargo) | ubuntu-24.04-arm | 40 |
| Binding packages, moq stand-in build (ios-sim / ios / catalyst) | macos-26 | 40 / 39 / 24 |
| Binding packages, moq stand-in build (android-x86 / arm64 / arm) | ubuntu-24.04 | 32 / 27 / 26 |
| React Native on iOS / Hermes / Android | macos-latest / arm / ubuntu-24.04 | 21 / 13 / 12 |
| Export to Kotlin on Android (API 24, 35, 32-bit, 16 KB) | ubuntu-24.04 | 15 |
| Export moq-net to C++ (MSVC) | windows-latest | 13 |
| Packages / Stage moq's API (each) / Web binding in browsers | various | 9 / 7-8 / 7 |

Binding packages alone is 123 jobs and 866 job-minutes, and its moq stand-in builds are the
critical path. The moq export, about 8 minutes of moq's build a target, recurs in nearly
every long job.

- **Runners.** Linux release checks run on the self-hosted `public` class (x86_64 hosts),
  Windows on `public-windows` (kixel-ai/dotfiles' runner classes plan). macOS has no public
  self-hosted class, so macOS legs stay on GitHub's hosted runners and are the floor to cut.
  Linux arm64 legs stay on GitHub's native `ubuntu-24.04-arm` unless a host of ours is
  arm64. Batches stay hosted.
- **Caching.** Every leg compiles through the shared `mbx` remote cache, as the merge
  queue's build does; Nix through the binary caches, so `just gate` stops starting cold;
  and Quest's task-result cache replays checks whose inputs did not change, using the keyed
  steps [test verdict](/quest/m0/test-verdict.md) adds. A leg that runs cold where a cache
  should cover it is a bug.
- **Sharding.** Split the moq stand-in's Apple builds per target, the moq export from its
  protocol scripts and NativeAOT, and Binding packages' consumers from its builds; build the
  moq export once per target and hand it to every job that needs it as an artifact.
- **Out of the release checks** (signal in [nightly-batch](/quest/m0/nightly-batch.md)):
  Miri, Shapes, the protocol's long scripts, Census, Dispatch coverage, the crate corpus,
  Unity, and every bench (Benchmark, Bench the bindings at 47 minutes, Valgrind at about 50,
  Android's bench steps; moq's benches likewise stay moq's signal).
- **Emulation.** No qemu or binfmt leg exists. Every Android emulator here runs an x86_64 or
  x86 system image under KVM on an x86_64 host, which is hardware-accelerated, not
  emulation: Kotlin on Android (API 24 and 35 x86_64, API 24 x86 for 32-bit, the 16 KB-page
  x86_64 image), React Native on Android (API 35 x86_64), and Binding packages' Android and
  Flutter consumers (x86_64, API 24 and 35). They need `/dev/kvm` passed into the `public`
  runner's container, or they stay on hosted `ubuntu-24.04`. The iOS simulator legs run
  `aarch64-apple-ios-sim` natively on Apple silicon. The armv7 and arm64 Android libraries
  are built but never run; running them natively is signal for the Pi 5 `public-aarch32`
  class planned in [kixel-ai/dotfiles#511](https://github.com/kixel-ai/dotfiles/pull/511),
  not a release check.
- **x86_64 macOS** leaves CI first ([drop x86_64 macOS](/quest/m0/macos-x64-drop.md)), which
  removes the `macos-15-intel` legs (114 job-minutes a Nightly).

Report the release checks' wall time and job-minutes before and after, per job, and any
work moved to signal.

## Required

- [Release checks](/quest/m0/release-checks.md) - the workflow this makes fast

## Related

- [macOS export time](/quest/m0/nightly-green/macos-export-time.md) - the Apple Clang export's growth
- [Shapes runner](/quest/m0/nightly-green/shapes-runner.md) - a signal suite that also outgrew its runner
