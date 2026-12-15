# [XS] Measure the macOS Developer Tools exemption on first launch

## Goal

Measure on `mini` whether exempting the processes agents launch builds from as macOS Developer Tools removes the first-launch tax [macOS first launch](/bench/build/README.md#macos-first-launch) measured on every freshly linked binary (about 80 ms per new Mach-O plus an XProtect scan at about 5 ms per MB: 732 ms for a fresh moq-relay against 9 ms warm), and record the result there.

## Plan

- `syspolicyd` logs `Doing an XProtect scan b/c not exempt` after asking TCC for `kTCCServiceDeveloperTool` on the launching process, so the exemption is the switch to test; rerun [macos-first-launch.sh](/bench/build/macos-first-launch.sh) with `REAL_BIN` set to a moq-relay debug build under the exempt SSH session and compare against the non-exempt baseline already recorded in [bench/build/README.md](/bench/build/README.md#macos-first-launch) (since exempting `/usr/libexec/sshd-keygen-wrapper` makes all SSH sessions exempt; maintainer cleared the Developer Tools toggle on `mini` on 2026-12-15 and verified `syspolicyd` returns exempt over SSH: `GK evaluateScanResult: 2, ..., 0, 0, 1, 1, 0, 0, 0`, zero XProtect scan).
- If it removes the tax, file a dotfiles issue to exempt every macOS agent host the same way.
- If only the fixed 80 ms remains, or the exemption cannot reach SSH sessions, add a quest extending [vango's Linux prelinking](/vango/README.md) to a Mach-O dylib of third-party crates for macOS dev links: a small executable on a warm dependency dylib launched in 85 ms against 859 ms for the same code linked into one 150 MB file.

## Role

- advice

## Hosts

- macos - measures macOS code-signing launch policy on `mini`
