# [S] Count build-bench instructions on every core type

## Goal

`just bench` ([run.sh](/bench/build/run.sh)) and `just bench-nix` ([nix.sh](/bench/build/nix.sh)) report retired instructions that hold on a hybrid CPU, such as the fleet's Intel Core Ultra 7 270K Plus, as [vango-lib.sh](/bench/build/vango-lib.sh)'s `measure` does: both read hyperfine's count, which on that host read 19.5M instructions for a multi-process command that `perf stat --no-scale` counted at 5.4G, and perf's default scaling moved identical compiles by up to 50%.

## Plan

- Run each timed command under `perf stat --no-scale -x, -e instructions:u` and sum its lines, one per core type, in place of hyperfine's `instructions`.
- Check with the A/A control variants on a hybrid host: their instructions should match their base's to within 1%.

## Hosts

- linux - perf counters are Linux-only
