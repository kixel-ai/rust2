# [M] Dispatch coverage (ffi) finishes its fixture tests inside nextest's bound

## Goal

The nightly `Dispatch coverage (ffi)` job (`sh/coverage.py ffi`: the module's tests cold under strace on a 4-vCPU `ubuntu-24.04` runner) passes every run, with its slowest healthy test well inside the bound `nightly/.config/nextest.toml` gives it. Non-goals: dropping the strace coverage of a test, or raising a bound to cover a slowdown nobody explained.

## Plan

Found by the 2026-12-11 triage of scheduled Nightly run [48899499999](https://github.com/kixel-ai/rust2/actions/runs/48899499999) (`971c7a8c`), where `rust2-ffi-tests::fixtures api_cpp` hit `TIMEOUT [600.052s]`, the fixtures' `slow-timeout` of 60 s times 10.

Evidence, from the same job's logs:

| Test | 2026-12-09 (`2d8816e3`) | 2026-12-10 (`ee5f8abb`) | 2026-12-11 (`971c7a8c`) |
|---|---:|---:|---:|
| `api_cpp` | 361 s | 391 s | over 600 s |
| `api_abi3t` | 323 s | 334 s | 564 s |
| `api_go` | 326 s | 317 s | 459 s |
| `api_c` | 215 s | 216 s | 374 s |
| loom `future::flaws_are_caught` | 1.2 s | 1.1 s | 4.3 s |
| loom `thread::flaws_are_caught` | 1.8 s | 1.8 s | 5.1 s |

- Every test slowed between the last two runs, the loom models nearly fourfold, so the cause is in the test binary rather than in one fixture.
- The run's head is [#1615](https://github.com/kixel-ai/rust2/pull/1615), which builds `rust2-ffi-tests` unoptimized in dev. It measured loom CPU and warm `just test --only=ffi` on a 32-thread host, not this job's strace on 4 vCPUs. [#1614](https://github.com/kixel-ai/rust2/pull/1614), which leaves the exporter itself (`rust2-ffi`, the generators) unoptimized too, landed after the run, so the cold exports this job times may slow further. The window `ee5f8abb..971c7a8c` also holds [#1576](https://github.com/kixel-ai/rust2/pull/1576) (batched VM cases) and [#1600](https://github.com/kixel-ai/rust2/pull/1600) (the tests' own package).
- One run is one sample: the next scheduled run's times say whether it holds.

Steps:

- Time `nix develop --command nix shell .#strace --command python3 -I sh/coverage.py ffi` confined to 4 CPUs at `ee5f8abb`, `971c7a8c`, and `main`, and attribute the growth to its PR.
- Cut the cost at its source: what the test binary itself computes around each fixture (step digests, transcript and shape generation), or the optimization level of the code that computes it, keeping the edit-rebuild gain #1615 measured.
- Change a bound in `nightly/.config/nextest.toml` only to match a measured healthy time, and say so in its comment.
- Validate with the confined coverage run, recording `api_cpp`'s time against its bound in the PR.

## Hosts

- linux - `strace` and the job's `nix develop` shell on x86_64.
