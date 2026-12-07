# [S] Fix strace PTRACE_LISTEN abort on coverage package lane

## Goal

Fix the `strace` `PTRACE_LISTEN: Input/output error` abort in `sh/coverage.py` when tracing the `package` module and preserve failing trace files for diagnosis, so nightly `Dispatch coverage` passes reliably without pushing `ffi` or `ts` coverage past their 90-minute timeout. Non-goal: changing dispatch coverage rules.

## Plan

- Reproduce locally with `python3 -I sh/coverage.py package` (reproduces ~1/3 runs on Linux right around `[package_std] web 0.1.0`, the final line of `package.py std --check --release`).
- `sh/coverage.py:157-171` runs `strace -f -ff -qq -y --seccomp-bpf` inside a `TemporaryDirectory` that deletes trace files on failure, hiding which child stopped and why. Preserve or report the failing PID's trace tail when `strace` fails.
- Investigate the interaction between `sh/dispatch.sh:382-402` (`lanes()` enabling `set -m` job control for parallel `test_package` / `test_package_std` lanes) and `strace --seccomp-bpf`: note that disabling `set -m` while parallel lanes stay enabled breaks `end_lanes`'s process-group `TERM` cancellation, so prefer sequential lane execution under `coverage.py` (or preserving per-lane process groups) if that resolves `PTRACE_LISTEN` without dropping `--seccomp-bpf`.
- Verify repeated runs of `python3 -I sh/coverage.py package` and confirm `ffi`/`ts` coverage runtime stays well within the 90-minute nightly timeout.

## Closes

- [#1453](https://github.com/kixel-ai/rust2/issues/1453)
