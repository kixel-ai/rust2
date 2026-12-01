# Scheduled CI on main passes every run

## Goal

Every job of rust2's scheduled workflows on `main` (`nightly.yml` and `valgrind.yml`)
passes on every run, so a red run means a new break. Each red job is fixed at its root
cause or deliberately removed: there is no quarantine list. Non-goals: making the suites
faster or cheaper, and the schedule itself.

## Plan

Decided by the maintainer, in the cross-repository CI plan:

- ✅ 2026-11-30: heavy suites run on `main` every 6 h whenever `main` changed (coalesced
  batches, [nightly batch](/quest/m0/nightly-batch.md)), and every red scheduled workflow or
  job is fixed or deliberately removed, with no quarantine list.
- ✅ 2026-12-01: batches are signal and alerts only, scoped per suite; a release instead runs
  its own [release checks](/quest/m0/release-checks.md) on its candidate, so a red batch
  holds no release, but a red suite that is also a release check blocks every release until
  it is fixed. This supersedes the 2026-11-30 rule that a red nightly blocks releases.

Measured 2026-11-23 to 2026-11-30 on scheduled runs of `main`: Nightly passed 0 of 7 (97%
red over 30 days, about 526 job-minutes a run) and Valgrind 1 of 6. Triaged from the
scheduled run at `cac9761c`
([46494457546](https://github.com/kixel-ai/rust2/actions/runs/46494457546)), the dispatch at
`c34b2116` ([46549831559](https://github.com/kixel-ai/rust2/actions/runs/46549831559)), and
each job's pass/fail history over the 40 runs since 2026-10-23. Each child quest owns one
root cause:

| Job | Since | Cause | Quest |
|---|---|---|---|
| Bench the bindings; Valgrind | 2026-11-26 | swole's source path is never fetched | [swole source](/quest/m0/nightly-green/swole-source.md) |
| Export to Kotlin on Android (API 24, 32-bit) | 2026-11-24 | `api.kt` names `WORD`, which a 32-bit export lacks | [Kotlin's WORD](/quest/m0/nightly-green/kotlin-word.md) |
| Export to C under sanitizers and Miri | 2026-11-23 | the dev shell's `_PYTHON_SYSCONFIGDATA_NAME` breaks the debug CPython | [debug CPython's sysconfig](/quest/m0/nightly-green/python-sysconfig.md) |
| Export moq-net to C++ (MSVC), `api_cpp` | 2026-11-20 | the C++ transcript narrows `int` literals (C4244 under `-WX`) | [C++ transcript literals](/quest/m0/nightly-green/cpp-transcript-literals.md) |
| Export moq-net to C++ (MSVC), `api_cpp_protocol` | 2026-11-20 | `protocol.cpp` writes text-mode stdout on Windows | [C++ protocol newlines](/quest/m0/nightly-green/cpp-protocol-newlines.md) |
| Packages (fixtures without the sysroot) | 2026-11-14 | a trait object's auto traits are named in an order std's build decides | [dyn auto-trait order](/quest/m0/nightly-green/ts-auto-trait-order.md) |
| Shapes in every language | 2026-11-20 | the hosted runner shuts down mid-run | [shapes runner](/quest/m0/nightly-green/shapes-runner.md) |
| Dispatch coverage (ffi) | 2026-11-28 | loom models time out under strace | [coverage's loom timeouts](/quest/m0/nightly-green/coverage-loom.md) |
| Binding packages, api fixture, Windows build | 1 of 14 runs | `api.lib` differs between two builds | [Windows static library](/quest/m0/nightly-green/windows-lib-repro.md) |
| Export moq-net to C++ (Apple Clang) | 2026-12-01 | the export step grew from 7 to over 77 minutes | [macOS export time](/quest/m0/nightly-green/macos-export-time.md) |
| Newest nightly (canary) | every run | red by design until the next bump; decided dispatch-only | [canary](/quest/m0/nightly-green/canary.md) |

Seen once and gone since, with no quest: on 2026-11-27 rustup's download of a channel
manifest and an artifact listing timed out on macOS (Binding packages); on 2026-11-28 the
bench shell built Firefox from source after [#1066](https://github.com/kixel-ai/rust2/pull/1066)
moved nixpkgs, failing Benchmark, Web binding in browsers, and Bench the bindings; and on
2026-11-27 and 2026-11-28 rust2-ffi's warnings on Windows failed Stage moq's API (Windows)
and MSVC. A recurrence of any of them gets its own quest here.

Agents' dispatches of `check.yml` on `quest/*` branches failed 62% of the time over 30 days,
but they share no cause with these: the failures sampled are the branches' own work in
progress (most of them `api::WORD` missing on React Native's 32-bit targets on 2026-11-24,
which [#993](https://github.com/kixel-ai/rust2/pull/993) fixed and whose test change caused
the Kotlin failure above), and no agent has dispatched it since the merge queue became the
only CI build on 2026-11-28 ([#1078](https://github.com/kixel-ai/rust2/pull/1078)).

Each quest reproduces its failure before fixing it, with the job's own command on a host of
its platform, and validates the fix the same way, since pull requests run no CI. The epic
finishes when one scheduled Nightly run and one scheduled Valgrind run on `main` each pass
every job, or, once [nightly batch](/quest/m0/nightly-batch.md) lands, when every suite's
incident is resolved by a passing run of that suite. Until then Nightly's Report job closes
[#766](https://github.com/kixel-ai/rust2/issues/766), "The nightly fails", on a Nightly pass
alone, since it reads only its own workflow's jobs, so check Valgrind's run separately.
