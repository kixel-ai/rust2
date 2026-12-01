# [M] Bring the macOS moq export back inside its job

## Goal

Nightly's "Export moq-net to C++ (Apple Clang)" finishes its Export step (`just ffi
moq-cpp`) well inside the job's 90 minutes, and its time stops growing with each change.

## Plan

Cancelled at the 90-minute timeout on the 2026-12-01 dispatch at `c34b2116`
([job 142309991259](https://github.com/kixel-ai/rust2/actions/runs/46549831559/job/142309991259)),
after `just ffi test cpp` and `just ffi test python` passed; the runner then terminated an
orphaned `rustc` and `cargo`. It was not a hang: the step had been growing on every run.
Its time on main's Nightly:

| date | 11-12 | 11-13 | 11-14 | 11-19 | 11-22 | 11-24 | 11-27 | 11-28 | 11-29 | 11-30 | 12-01 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| minutes | 7 | 12 | 25 | 29 | 28 | 34 | 36 | 36 | 53 | 54 | >77 |

In the cancelled run, rustc's warnings for the same moq crates (`kio`, `moq-net`,
`moq-mux`) print four times, at 01:20, 01:40, 02:08, and 02:22, so the export compiles moq's
crates once a round, about 20 minutes each, on the 3-core macOS runner. The two largest
jumps are 2026-11-28 to 11-29 (36 to 53 minutes) and 2026-11-30 to 12-01 (54 to more than
77). [#1107](https://github.com/kixel-ai/rust2/pull/1107), in the first jump's range, split
the Kotlin and Node builds into target directories of their own, which adds build rounds,
while this job's C++ and Swift checks link only `libmoq.a`: start by giving those checks a
static-library-only build. Then find what each remaining round is (a target, a facade, or a rebuild cargo cannot reuse) and why
the round count or length grew, from the step's log and a timed local run on macOS
(`just ffi moq-cpp`), then remove the repeated work. Raising the timeout does not meet the
goal.

Culprit: no single PR; the time grew across many. Bisect the two jumps by the step's time
on each commit if the logs do not name the change.

## Hosts

- macos - the slow export is the macOS job's

## Related

- [Test verdict](/quest/m0/test-verdict.md) - the same export dominates a developer's wait
