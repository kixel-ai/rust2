# [S] Package a web binding locally in the dev shell

## Goal

`package.py web`, the command the nightly and every release package a web binding with, runs in the Nix dev shell as it does on CI's rustup runners, so a size or packaging regression reproduces locally in one command. Non-goals: changing what the package holds.

## Plan

Found by [kixel-ai/rust2#1641](https://github.com/kixel-ai/rust2/pull/1641), which had to shim it to bisect the moq stand-in's JSR package:

- `package.py` runs `rustup target add`, and the dev shell has no `rustup`.
- Its `rust2_ffi` runs `cargo run` in `nightly/`, and its `cargo` the module's build in the package's directory, each relying on rustup to pick the toolchain file nearest that directory. The dev shell's `cargo` is the stable toolchain's, so the exporter fails to find `rustc_driver`; the shell exports the nightly as `RUST2_TS_TOOLCHAIN`, which `ffi/justfile` puts on `PATH` for its own recipes.
- It needs `RUST2_STD` at the checkout's `ffi/std`, which nothing local sets.

Steps:

- Keep `package.py` on rustup's toolchain pick alone, changing it only to skip `rustup target add` where no `rustup` is, failing if the toolchain lacks the target.
- Add a `just standin-web-package` recipe that gives each of `package.py`'s cargo calls the toolchain rustup would pick, the dev shell's nightly (`RUST2_TS_TOOLCHAIN`) for the exporter's `cargo run` in `nightly/` and its stable cargo for the module's build, as CI's rustup does (#1641's bisect did it with a `cargo` shim on `PATH` reading the nearest `rust-toolchain.toml`), since the two toolchains' modules differ by 0.13 MiB. `ffi/justfile` exports the nightly to every recipe, so the recipe lives in the root `justfile` or clears it. It runs the stand-in's `package.py web` as the nightly's `Binding packages / moq stand-in / web` job does, with `RUST2_STD` set, into `target/`, so the next size bisect runs it at each commit.
- Exercise it on Linux in the dev shell, against the size the latest nightly reports.
