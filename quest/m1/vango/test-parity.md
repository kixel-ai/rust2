# [M] Verify Vango test parity and retire Swole test and nextest

## Goal

Run the full `moq` and `rust2` suites with default `vango test` on Linux and macOS and match Cargo’s test selection and outcomes, before replacing `cargo nextest` and retiring [Swole test](https://github.com/kixel-ai/swole/issues/294).

## Plan

Test selection already matches on both OSes and both suites, and the foreign runners and native link keys are [verified](/vango/README.md#run-tests). Outcomes do not match. The table counts against nextest, since about 110 moq tests also fail under plain `cargo test`. Tests that pass under nextest and fail under Vango, on 2026-12-22:

| Suite | Tests | Default | `--host` |
| --- | --- | --- | --- |
| moq, Linux | 16459 | 472: 396 wait on real time, 41 need their own process, 27 write outside the sandbox | 43: 41 need their own process |
| moq, macOS | 16140 | 362: 299 wait on real time, 58 need their own process | 42: 40 need their own process |
| rust2, Linux | 1128 | 372: about 216 write or read outside the sandbox, 79 wait on real time, most others run nested builds | about 40 with `--timeout 10m`: nearly all run Vango inside Vango |
| rust2, macOS | 1021 | 246: 179 wait on real time | 1 with `--timeout 10m` |

These gaps exist under either answer below:

- **A process per test**: Vango runs a target's tests in shared batches, as `cargo test` does, while nextest gives each its own process. About 40 `moq` tests install process-wide state, such as a `CryptoProvider`, and check for it. Make them pass under stock `cargo test`.
- **Vango inside Vango on Linux**: an inner Vango mounts its own `/vango`, which hides the outer one that holds its executable and shared libraries. Keep the outer mounts reachable.
- **Time limits**: the 60 s default stops `ffi/tests/fixtures.rs` cases that `.config/nextest.toml` gives 10 minutes. Have the rust2 recipe pass a limit, or make the cases faster.

Then triage the rest and repeat the comparison without package exceptions. On a host that runs mbx, point `target` at a plain directory: mbx evicts a managed one while Vango is using it.

## Waiting

- Maintainer: Default `vango test` ends any test that waits on real time and sandboxes its files, as [decided](https://github.com/kixel-ai/rust2/pull/1850#issuecomment-7719465125) when five kio tests were known to fail. The full suites now show about 400 such failures in moq on Linux and 250 to 370 in rust2, many in tests that must start compilers or daemons. Which behavior should replace nextest?
  - Run full suites with `--host` and keep strict defaults elsewhere (Recommended) - reaches parity once the gaps above close, but `--host` runs replay no saved verdicts, and this changes the Goal from default `vango test`
  - Keep strict defaults everywhere - every passing test can be replayed, but hundreds of moq and rust2 tests must be rewritten first
  - Make `--host` behavior the default - matches Cargo for everyone, but verdict replay becomes opt-in
