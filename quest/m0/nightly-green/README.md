# [XS] Scheduled CI on main passes every run

## Goal

Every job of rust2's scheduled workflows on `main` (`nightly.yml` and `valgrind.yml`)
passes on every run, so a red run means a new break. Each red job is fixed at its root
cause or deliberately removed: there is no quarantine list. Non-goals: making the suites
faster or cheaper, and the schedule itself.

## Plan

Decided 2026-11-30 by the maintainer, in a cross-repository CI planning session in
kixel-ai/dotfiles: every red scheduled workflow or job is fixed or deliberately removed.
rust2's releases don't wait on a green nightly (maintainer,
[2026-12-01](https://github.com/kixel-ai/rust2/pull/1152#issuecomment-7316684003)), so a red
job here blocks no publish. The epic works on the schedules as they are today and needs
nothing from [nightly-batch](/quest/m0/nightly-batch.md), which is paused.

Measured 2026-11-23 to 2026-11-30 on scheduled runs of `main`: Nightly passed 0 of 7 (97%
red over 30 days, about 526 job-minutes a run) and Valgrind 1 of 6. Triaged from the
scheduled run at `cac9761c`
([46494457546](https://github.com/kixel-ai/rust2/actions/runs/46494457546)), the dispatch at
`c34b2116` ([46549831559](https://github.com/kixel-ai/rust2/actions/runs/46549831559)), and
each job's pass/fail history over the 40 runs since 2026-10-23. Each child quest owns one
root cause:

| Job | Since | Cause | Quest |
|---|---|---|---|
| Packages (fixtures without the sysroot) | 2026-11-14 | a trait object's auto traits are named in an order std's build decides | fixed by [#1165](https://github.com/kixel-ai/rust2/pull/1165) |
| Shapes in every language | 2026-11-20 | the C, C++, Go, and Swift drivers each called every shape from one function, whose compile ran the runner out of memory | fixed by [#1164](https://github.com/kixel-ai/rust2/pull/1164) |
| Dispatch coverage (ffi) | 2026-12-01 | rust2-ffi's cold build lists `ffi/release/`, outside its dispatch scope | fixed by [#1242](https://github.com/kixel-ai/rust2/pull/1242) |
| Packages (Encoder in Chromium) | 2026-11-29 | its snapshot predates [#1110](https://github.com/kixel-ai/rust2/pull/1110)'s `fmtDebugFields` lowering, and only this nightly-only step compares it | fixed by [#1303](https://github.com/kixel-ai/rust2/pull/1303) |
| Export moq-net to C++ (MSVC) | 2026-12-03, behind an earlier failure | `ffi/tests/protocol.py` wrote its transcript in Windows' text mode, as CRLF | fixed by [#1303](https://github.com/kixel-ai/rust2/pull/1303) |
| Export moq-net to C++ (MSVC), Binding packages (api fixture, c, Windows) | 2026-12-05 | MSVC finds `fail()` in `rt.hpp` ambiguous between `rs::fail` and `rs::detail::fail` ([#1392](https://github.com/kixel-ai/rust2/issues/1392)) | fixed by [#1445](https://github.com/kixel-ai/rust2/pull/1445) |
| Export to C under sanitizers and Miri | 2026-12-05 | `ffi/tests/api.cpp` replaces `operator new` and `delete`, which ThreadSanitizer's runtime defines too, so `api_tsan` fails to link ([#1239](https://github.com/kixel-ai/rust2/pull/1239)) | fixed by [#1319](https://github.com/kixel-ai/rust2/pull/1319) |
| Dispatch coverage (ffi), (ts) | 2026-12-04 | dispatch drops an added `main.rs` at a standalone workspace's root, such as `driver/pub/tests/fixture/`, which cargo takes as the enclosing member's test target ([#1300](https://github.com/kixel-ai/rust2/pull/1300)) | fixed by [#1319](https://github.com/kixel-ai/rust2/pull/1319) |
| Dispatch coverage (lint quest sh package release driver kla) | 2026-12-04 | `package`'s pattern misses the configs cargo, clippy, rustfmt, and git look for above rust2-std, and its std packages' `types.kt` and `module.modulemap` | fixed by [#1319](https://github.com/kixel-ai/rust2/pull/1319) |
| Dispatch coverage (lint quest sh package release driver kla) | 2026-12-05 | strace aborts the trace with `ptrace(PTRACE_LISTEN)`'s `Input/output error` during `package`, in 1 of 2 runs here and 1 of 3 locally | [#1453](https://github.com/kixel-ai/rust2/issues/1453) |
| React Native on Android and on iOS, Binding packages (moq stand-in, react-native-android and -ios) | 2026-12-05 | an object a script disposes has no method under `Symbol.dispose` in Hermes since `@rust2/std` took over its polyfill ([#1147](https://github.com/kixel-ai/rust2/pull/1147)) | [#1380](https://github.com/kixel-ai/rust2/issues/1380) |
| Binding packages (moq stand-in, web) | 2026-12-04 | `@kixel-ai/moq-ffi`'s jsr package is 91.5% of jsr's 20 MiB cap, past [#1154](https://github.com/kixel-ai/rust2/pull/1154)'s alert at 90% | [#1454](https://github.com/kixel-ai/rust2/issues/1454) |

Valgrind's scheduled runs pass every job since 2026-12-04, after [#1303](https://github.com/kixel-ai/rust2/pull/1303).

Seen once and gone since, with no quest: on 2026-11-27 rustup's download of a channel
manifest and an artifact listing timed out on macOS (Binding packages); on 2026-11-28 the
bench shell built Firefox from source after [#1066](https://github.com/kixel-ai/rust2/pull/1066)
moved nixpkgs, failing Benchmark, Web binding in browsers, and Bench the bindings; and on
2026-11-27 and 2026-11-28 rust2-ffi's warnings on Windows failed Stage moq's API (Windows)
and MSVC. A recurrence of any of them gets its own quest here.

Agents' dispatches of `check.yml` on `quest/*` branches failed 62% of the time over 30 days,
but they share no cause with these: the failures sampled are the branches' own work in
progress (most of them `api::WORD` missing on React Native's 32-bit targets on 2026-11-24,
which [#993](https://github.com/kixel-ai/rust2/pull/993) fixed), and no agent has dispatched it since
the merge queue became the only CI build on 2026-11-28
([#1078](https://github.com/kixel-ai/rust2/pull/1078)).

Each quest reproduces its failure before fixing it, with the job's own command on a host of
its platform, and validates the fix the same way, since pull requests run no CI. The epic
finishes when scheduled runs on `main` pass every job of both suites: one Nightly run and
one Valgrind run, each passing. Nightly's Report job closes the open "The nightly fails"
issue, now [#1222](https://github.com/kixel-ai/rust2/issues/1222), on a Nightly pass alone,
so check Valgrind's run separately. Leave the issue for the Report job:
[#766](https://github.com/kixel-ai/rust2/issues/766) was closed by hand on 2026-12-01 while
the suite was still red, and the next scheduled run opened #1222. Its first run, at
`1895a65b`, failed only jobs this table owns or that have since been fixed
([#1163](https://github.com/kixel-ai/rust2/pull/1163) for MSVC's `api_cpp`). If
[nightly-batch](/quest/m0/nightly-batch.md) resumes and lands first, Valgrind's own schedule
is gone and it is one Nightly run whose Valgrind call passed too.

## Closes

- [#1222](https://github.com/kixel-ai/rust2/issues/1222)
