# [M] Keep the nightly Shapes job's runner alive

## Goal

Reproduce, root-cause, and fix whatever ends the nightly `Shapes in every language` job (`just ffi shapes` on `ubuntu-24.04-arm`) before its tests finish, so it passes every run inside its 60-minute job. Non-goals: sampling fewer shapes or languages, a larger runner, or a retry.

## Plan

Found by the 2026-12-11 triage of scheduled Nightly run [48899499999](https://github.com/kixel-ai/rust2/actions/runs/48899499999) (`971c7a8c`).

Evidence:

| Run | Head | Outcome |
|---|---|---|
| 2026-12-07 | `696f2e2d` | Passed: 9 tests in 1608 s (`kotlin` 180 s, `c` 348 s, `cpp` 632 s, `go` 1292 s). |
| 2026-12-08 | `a93e1a25` | Cancelled at the job's 60-minute timeout. |
| 2026-12-09 | `2d8816e3` | `The runner has received a shutdown signal` 24 minutes into the job: `cpp` at 1181 s, `go` 646 s, `swift` 341 s, `web` 170 s. |
| 2026-12-10 | `ee5f8abb` | The same after 23 minutes: `cpp` at 1163 s, `go` 618 s, `swift` 316 s, `web` 145 s. |
| 2026-12-11 | `971c7a8c` | The same after 14 minutes: `cpp` and `go` at 694 s, `swift` 94 s, `web` 57 s, after `kotlin` passed in 589 s and `c` in 637 s. |

- Each death comes while `cpp`, `go`, `swift`, and `web` build together on the runner's 4 vCPUs and 16 GB, far short of the job's timeout. nextest and the runner log the SIGTERM within about a tenth of a second of each other, so the runner's whole service was stopped rather than one process killed, and nothing in `ffi/tests` signals a process group but the protocol tests' own children. A hosted runner out of memory or disk ends this way, which is unproven until measured.
- The seed changes daily (`RUST2_SHAPES_SEED=20261211` on 2026-12-11), so no single drawn shape explains three runs.
- The break is in `696f2e2d..a93e1a25`, the window in which [#1519](https://github.com/kixel-ai/rust2/pull/1519) added hash collections, `Arc`, `i128`, nested `Option`, and inner `Result` to every binding, and so to the shapes sampled. `kotlin` and `c` took two to three times longer on 2026-12-11 than on 2026-12-07.

Steps:

- Reproduce with `RUST2_SHAPES_SEED=20261211 just ffi shapes` confined to the runner's size (a cgroup of 4 CPUs and 16 GB, on aarch64 Linux where one is at hand), recording each test's wall time, the cgroup's peak memory, and the disk written at `696f2e2d` and at `main`.
- Name what grew: the language, the process (exporter, `rustc` on the glue, `clang++`, `go build`, `swiftc`, or the web build), and the shapes that cost it.
- Fix that cost where it is made (the generated code's size or how the test builds it). Only if a healthy run's peak still cannot fit four heavy builds at once, bound them with a nextest test group.
- Validate with the same confined run finishing inside the job's timeout with memory to spare, recording both numbers in the PR.

## Hosts

- linux - the job's `nix develop` shell and a cgroup that confines CPU and memory.
