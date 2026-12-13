# [L] Load a generated mono-bank into vango's workspace compiles

## Goal

`vango` generates, once per lockfile, a crate that pre-instantiates the third-party generic instances its workspace's compiles codegen, and loads it into every target compile of a workspace member, so a warm test build reuses them instead of codegenning each again.

## Plan

- [The prototype](/bench/build/README.md#generic-sharing-under-vango) saved 4.3% of moq's edited test build and 10.9% of rust2's, nothing on a cold test build, and cost 2.3% more on moq's cold `build`; rerun `bench/build/mono-bank.sh` against the implementation.
- Load the bank with `-Z unstable-options --extern force:mono_bank=<rlib>` into target compiles of workspace members only, never host compiles, so it needs a nightly toolchain or `RUSTC_BOOTSTRAP`.
- Generate it from a `-Z print-mono-items` census of a cold build as [mono_bank.py](/bench/build/mono_bank.py) does, and keep it fixed until the lockfile changes, since a new bank rebuilds every member.

## Waiting

- Maintainer: Should vango ship a generated mono-bank? Its prototype, drop glue included, saves 46G instructions (4.3%) of moq's edited test build and 24G (10.9%) of rust2's, but nothing on a cold test build, since the bank's own compile costs what it saves; it costs 2.3% (moq) and 0.9% (rust2) more on a cold build, makes a lockfile bump of any of 97 crates rebuild all 12 of moq's members instead of 4.3 on average, needs unstable rustc flags that vango's stock-stable core avoids, and names only 39 to 40% of the candidate instances without rustc's help.
  - Close it (Recommended) - under 5% of moq's warm test build does not pay for the cold-build and lockfile-bump costs or the unstable flags
  - Implement it for nightly toolchains - takes the 4.3 to 10.9% warm test-build saving where vango already runs nightly

## Hosts

- linux - [the build-speed benchmark](/bench/build/README.md) reads perf counters in a Linux Nix dev shell

## Related

- [Add --profile monomorphization bloat report to rust2-lite](/quest/m2/lite-mono-bloat.md) - reports which generic instantiations dominate compile CPU
- [a rustc fork](/quest/m4/fork.md) - only rustc could name the instances behind private paths and closures
