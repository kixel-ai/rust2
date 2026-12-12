# Scheduled CI on main passes every run

## Goal

Every job of rust2's scheduled workflows on `main` (`nightly.yml` and `valgrind.yml`) passes on every run, so a red run means a new break. Each red job is fixed at its root cause or deliberately removed: there is no quarantine list. Non-goals: making the suites faster or cheaper, and the schedule itself.

## Plan

Decided 2026-11-30 and 2026-12-01 (maintainer): every red scheduled workflow or job is fixed or deliberately removed; releases do not wait on a green nightly, and this epic works on today's schedules independent of paused [nightly-batch](/quest/m3/nightly-batch.md).

Open failures remaining (earlier rows from 2026-11-14 through 2026-12-11 were fixed in `#1164`, `#1165`, `#1242`, `#1303`, `#1319`, `#1445`, `#1458`, `#1459`, `#1460`, `#1504`, `#1630`, and `#1643`):

| Job | Since | Cause | Owner |
|---|---|---|---|
| Export to Kotlin on Android (API 35, 16 KB pages) | 2026-12-07 | `dalvikvm` segfaults in the api fixture's `owned` case ~1 in 25 runs ([#1521](https://github.com/kixel-ai/rust2/issues/1521)). The lane did not run from 2026-12-08 through 2026-12-11, while the 32-bit lane before it failed to compile | [android-16k-owned-segfault](/quest/m0/nightly-green/android-16k-owned-segfault.md) |
| Shapes in every language (`swift`) | 2026-12-08 | Swift traps with `a buffer has no owner to share` on a `Vec<u8>` inside an aggregate, on every seed; hidden until the runner stopped shutting down ([#1643](https://github.com/kixel-ai/rust2/pull/1643)) | [shapes-swift-buffer-owner](/quest/m0/nightly-green/shapes-swift-buffer-owner.md) |
| Shapes in every language (`go`) | 2026-12-08 | The Go driver does not build for a `maybe_N` of a list of options, drawn on some seeds | [shapes-go-maybe-slice](/quest/m0/nightly-green/shapes-go-maybe-slice.md) |
| Binding packages / moq stand-in / web | 2026-12-08 | rust2 grew the stand-in's JSR package by 0.70 MiB in a day, to 95.18% of JSR's cap, past its 95% alert | [jsr-web-size](/quest/m0/nightly-green/jsr-web-size.md) |
| Binding packages / api fixture / build (windows) | 2026-12-10, once | A rebuild of the MSVC `api.lib` made other bytes | [msvc-api-lib-rebuild](/quest/m0/nightly-green/msvc-api-lib-rebuild.md) |
| Dispatch coverage (ffi) | 2026-12-11 | `api_cpp` ran past its 600-second bound after every ffi test slowed in `ee5f8abb..971c7a8c` | [coverage-ffi-timeout](/quest/m0/nightly-green/coverage-ffi-timeout.md) |

The `nix.kixel.quest` downloads that answered a resumed `Range` request with 200 ([kixel-ai/quest#1625](https://github.com/kixel-ai/quest/issues/1625), moved from [kixel-ai/dotfiles#736](https://github.com/kixel-ai/dotfiles/issues/736), both closed) last failed a job on 2026-12-09: the two NARs that failed then answer 206 as of 2026-12-11, and Valgrind has passed every scheduled run since 2026-12-07.

Each quest reproduces its failure before fixing it on a host of its platform and validates the fix the same way. The epic finishes when scheduled runs on `main` pass every job of both `nightly.yml` and `valgrind.yml`. Leave [#1222](https://github.com/kixel-ai/rust2/issues/1222) for Nightly's Report job to close automatically (check Valgrind's run separately).

## Closes

- [#1222](https://github.com/kixel-ai/rust2/issues/1222)
