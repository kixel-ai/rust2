# [XL] Verify Vango test parity and retire Swole test and nextest

## Goal

Run the full `moq` and `rust2` suites with default `vango test` on Linux and macOS and match Cargo’s test selection and outcomes. Then replace `cargo nextest`, retire [Swole test](https://github.com/kixel-ai/swole/issues/294) and delete `--no-sandbox` and `--real-time`.

## Plan

Decided 2026-12-22 (maintainer):

- ✅ Default `vango test` replaces nextest for the full suites everywhere, so rewrite the tests that fail under it (rejected: running the full suites with `--host`; making `--host` behavior the default).
- ✅ `--host` is gone. `--no-sandbox` and `--real-time` stay until both suites pass by default, then this quest deletes them (rejected: deleting all three at once, now or at parity).

Test selection already matches on both OSes and both suites, and the foreign runners and native link keys are [verified](/vango/README.md#run-tests). Outcomes do not match. The table counts against nextest, since about 110 moq tests also fail under plain `cargo test`. Tests that pass under nextest and fail under default `vango test`, on 2026-12-22:

| Suite | Tests | Failures |
| --- | --- | --- |
| moq, Linux | 16459 | 472: 396 wait on real time, 41 need their own process, 27 write outside the sandbox |
| moq, macOS | 16140 | 362: 299 wait on real time, 58 need their own process |
| rust2, Linux | 1128 | 372: about 216 write or read outside the sandbox, 79 wait on real time, most others run nested builds |
| rust2, macOS | 1021 | 246: 179 wait on real time |

Close each group:

- **Real time**: pause the test clock or await the event instead of sleeping. Tests of real sockets, compilers and daemons wait too, so find what they can await.
- **Files outside the sandbox**: write to the test's scratch directory, not the checkout. If a group needs a host path that is safe to key, such as a toolchain, grant it in the sandbox rather than per test.
- **A process per test**: Vango runs a target's tests in shared batches, as `cargo test` does, while nextest gives each its own process. About 40 `moq` tests install process-wide state, such as a `CryptoProvider`, and check for it. Make them pass under stock `cargo test`.
- **Vango inside Vango on Linux**: about 40 rust2 tests run an inner Vango, which mounts its own `/vango` and hides the outer one that holds its executable and shared libraries. Keep the outer mounts reachable.
- **Time limits**: the 60 s default stops `ffi/tests/fixtures.rs` cases that `.config/nextest.toml` gives 10 minutes. Have the rust2 recipe pass a limit, or make the cases faster.

Then triage the rest and repeat the comparison without package exceptions or either flag. On a host that runs mbx, point `target` at a plain directory: mbx evicts a managed one while Vango is using it.

Once both suites pass, switch the recipes from nextest and delete the two flags with their remaining callers: Vango's own tests, and the tokio and quinn [benchmarks](/bench/build/vango-lib.sh), whose suites we cannot rewrite, so those keep only their build timings.
