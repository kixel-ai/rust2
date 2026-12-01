# [S] Finish ffi's loom models under the dispatch coverage trace

## Goal

Nightly's "Dispatch coverage (ffi)" runs `ffi`'s whole check and test suite under strace to
the end, so it again checks what each test reads against `sh/dispatch.sh`.

## Plan

Failing since 2026-11-28, every run, after passing through 2026-11-27
([job 142115467356](https://github.com/kixel-ai/rust2/actions/runs/46494457546/job/142115467356)):

```
[ffi] TIMEOUT [ 120.005s] ( 16/220) rust2-ffi::borrow biased_readers_and_writer
[ffi] TIMEOUT [ 120.008s] ( 17/220) rust2-ffi::hold abandon_against_biased_calls
[ffi] TIMEOUT [ 120.007s] ( 19/220) rust2-ffi::hold checked_close_against_calls
ffi failed under strace, so what it reads is unknown
```

The loom models take 10 to 30 seconds untraced, and `sh/coverage.py` already traces with
`--seccomp-bpf`, so the default profile's 120-second bound (`ffi/.config/nextest.toml`) was
enough until 2026-11-28. The range from the last pass (`6148d502`) to the first failure
(`49339b0d`) leaves the loom models and the nextest settings unchanged, though
[#1063](https://github.com/kixel-ai/rust2/pull/1063) made `api_csharp` compile more in the same
run. It also moves nixpkgs, which supplies the job's strace (`nix shell --inputs-from .
nixpkgs#strace`), by following quest's ([#1066](https://github.com/kixel-ai/rust2/pull/1066)).
Compare one model's time under the old and new strace on x86_64, holding the checkout and
shell fixed and swapping only strace, before choosing a fix. Fix the cause of the slowdown, or trace
fewer syscalls for what coverage needs; raising the bound for traced runs is acceptable
only if the measurement shows the models are healthy and strace's cost is the whole gap.

Reproduce with the job's command, `nix develop --command nix shell --inputs-from .
nixpkgs#strace --command python3 -I sh/coverage.py ffi`, on x86_64 Linux.

Culprit: no single PR is confirmed; the suspect is
[#1066](https://github.com/kixel-ai/rust2/pull/1066), the only change in the range that can
slow a traced run.

## Related

- [Test verdict](/quest/m0/test-verdict.md) - its open
  [#1143](https://github.com/kixel-ai/rust2/pull/1143) replays loom models, which a coverage
  run must still execute to see what they read
