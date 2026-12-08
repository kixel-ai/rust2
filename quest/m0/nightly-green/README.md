# Scheduled CI on main passes every run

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
| Binding packages (moq stand-in, react-native-android/ios), React Native on Android/iOS | 2026-12-03 | Metro `inlineRequires` evaluates `[Symbol.dispose]()` before requiring `@rust2/std` ([#1380](https://github.com/kixel-ai/rust2/issues/1380)) | fixed by [#1460](https://github.com/kixel-ai/rust2/pull/1460) |
| Binding packages (moq stand-in, web) | 2026-12-04 | JSR web package crossed 90% of JSR's 20 MiB cap from moq's own growth ([#1454](https://github.com/kixel-ai/rust2/issues/1454)) | alert raised to 95% by [#1459](https://github.com/kixel-ai/rust2/pull/1459) |
| Dispatch coverage (package) | 2026-12-05 | `strace` aborts tracing `package` with `PTRACE_LISTEN: Input/output error` ([#1453](https://github.com/kixel-ai/rust2/issues/1453)) | fixed by [#1458](https://github.com/kixel-ai/rust2/pull/1458) |
| Packages (fixtures without the sysroot), Dispatch coverage (ts) | 2026-12-07 | [#1485](https://github.com/kixel-ai/rust2/pull/1485)'s `CARGO_UNSTABLE_FINE_GRAIN_LOCKING` deadlocks the fixtures on cargo's package cache when they run cold: 33 of 92 timed out at 600 s on a cold Linux host, and none with it removed; the load timeouts [#1485](https://github.com/kixel-ai/rust2/pull/1485) meant to fix return with it, and [#1472](https://github.com/kixel-ai/rust2/issues/1472) is open again for them | fixed by [#1504](https://github.com/kixel-ai/rust2/pull/1504) |
| Dispatch coverage (lint quest sh package release driver kla), (ffi) | 2026-12-07, behind the earlier failures | `sh/coverage.py` counted a failed `open` of a target directory a member lacks, such as `ffi/benches`, as a read of its contents, so the check asked for a modification, which dispatch rightly ignores, instead of the addition that creates the directory | fixed by [#1504](https://github.com/kixel-ai/rust2/pull/1504) |
| Export to Kotlin on Android (API 35, 16 KB pages) | 2026-12-07 | `dalvikvm` segfaults in the api fixture's `owned` case about 1 run in 25 on that image, after a fresh push ([#1521](https://github.com/kixel-ai/rust2/issues/1521)) | [android-16k-owned-segfault](/quest/m0/nightly-green/android-16k-owned-segfault.md) |
| Unity / api fixture under IL2CPP, Dispatch coverage (lint quest sh package release driver kla), Valgrind's Count | 2026-12-06 | `nix.kixel.quest` answers a resumed download's `Range` request with a 200 after an HTTP/2 stream error, so nix gives up on the substituter ([dotfiles#736](https://github.com/kixel-ai/dotfiles/issues/736)) | open in kixel-ai/dotfiles |

Valgrind's scheduled runs passed every job on 2026-12-04, 2026-12-05, and 2026-12-07, after [#1303](https://github.com/kixel-ai/rust2/pull/1303), and failed on 2026-12-06 only on the cache row above.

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

The scheduled Nightly at `696f2e2d` (2026-12-07, [47902752081](https://github.com/kixel-ai/rust2/actions/runs/47902752081)) was the first with every earlier row fixed, and its Nightly jobs that failed are the ones the last four rows name.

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
