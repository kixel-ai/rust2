# Strict Vango replaces nextest

## Goal

The full `moq` and `rust2` suites run under plain `vango test` on Linux and macOS, with nextest's test selection and outcomes plus doctests, and Vango has no flag that relaxes it.

## Plan

Decided 2026-12-22 (maintainer), because "it's a forcing function to fix the tests instead of doing the slow thing":

- ✅ Strict default `vango test` replaces nextest for the full suites everywhere, so failing tests get rewritten (rejected: `--host` for the full suites; `--host` behavior as the default).
- ✅ Split the work: moq's tests, rust2's tests, Vango's own sandbox, then the switch (rejected: one quest; rust2 only for now). moq's tests are planned in [its quest tree](https://github.com/moq-dev/moq/tree/main/quest/0.22.0/strict-tests).
- ✅ Delete `--no-sandbox` and `--real-time` at the end, knowing Vango then can't run outside suites such as tokio's and quinn's (rejected: keeping `--real-time`; keeping both).

- ✅ 60 s is a firm limit for every default test, in every suite. An agent whose test can't fit stops and asks (rejected: a longer limit for named suites).
- ✅ Vango stops only [programs it built](/quest/m1/vango/strict-tests/unfit-tests.md) when they sleep, so tests that run the JVM, Cargo or FFmpeg stay in the default suite (rejected: running them nightly; a per-test opt-out).
- ✅ Ignored nightly tests run under stock `cargo test -- --ignored` once nextest is gone (rejected: keeping nextest for them; separate programs).
- ✅ A hardened private mount root replaces Landlock in [Vango's sandbox](/quest/m1/vango/strict-tests/vango-sandbox.md), starting with a small trial (rejected: an outer mount broker; keeping Landlock without nesting).

So a test of ours that sleeps or waits out a real timer is a slow test to fix, never a candidate for an exemption or a retry.

Test selection already matches on both OSes and both suites, except that default `vango test` also runs doctests. Outcomes do not. These pass under nextest and fail under default `vango test`, on 2026-12-22 ([#2143](https://github.com/kixel-ai/rust2/pull/2143)):

| Suite | Tests | Failures |
| --- | --- | --- |
| moq, Linux | 16459 | 472: 396 wait on real time, 41 need their own process, 27 write outside the sandbox |
| moq, macOS | 16140 | 362: 299 wait on real time, 58 need their own process |
| rust2, Linux | 1128 | 372: about 216 write or read outside the sandbox, 79 wait on real time, most others run nested builds |
| rust2, macOS | 1021 | 246: 179 wait on real time |

Compare against nextest, since about 110 moq tests also fail under plain `cargo test`. On a host that runs mbx, point `target` at a plain directory: mbx evicts a managed one while Vango is using it.
