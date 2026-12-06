# Local checks run on Windows

## Goal

An agent on a Windows host runs `just ci`, and the module recipes `just ci` calls (`just <module> lint`, `test`, `check`), for the modules its change touches, and gets the same verdict the merge queue would give. Where Windows cannot run a lane, the run refuses it loudly, naming the lane and why, and the merge queue covers it. No lane is skipped silently.

Agents never SSH to another host to build or test (maintainer, 2026-12-05), so a Windows agent has no other local signal before the queue.

Non-goals: a Windows leg in the merge queue (dotfiles' [runner-classes/windows](https://github.com/kixel-ai/dotfiles/blob/main/quest/m0/runner-classes/windows.md) rejects one), Nix or WSL on Windows (dotfiles' `quest/m0/windows/` non-goal), the recipes `just ci` doesn't run (`bench`, `corpus`, `sanitize`, `android`, `react-native-*`), and making the nightly's Windows jobs green (that's [nightly-green](/quest/m0/nightly-green/README.md), though the C++ fix here also clears its MSVC job).

## Plan

Decided 2026-12-05 in `/quest-plan`, under the maintainer's authorization to take the recommended option. The PR's `## Decisions` lists the rejected alternatives.

- ✅ **Tools come from a repository-owned mise config.** It pins, for Windows only, the versions the flake's dev shells carry, and a lint compares the two. Agents run `mise exec -- quest gate just ci` on Windows, just as they run `nix develop --command` elsewhere. `mise.windows.toml` holds the pins, and `sh/check-mise.py` the lint. Rejected alternatives: host-wide WinGet pins, a hand-rolled downloader, pixi, Nix in WSL, and SSH to a Linux host.
- ✅ **One refusal mechanism, owned by the dispatcher.** A lane that can't run on the host is declared with its reason in `sh/dispatch.sh`. The run runs what it can, prints the refused items last even after a failure, and exits 3 only if nothing failed. `sh/dispatch.sh` owns it, from [#1438](https://github.com/kixel-ai/rust2/pull/1438). Rejected alternatives: exiting 0 with a warning, which is a skip in practice, and refusing before running anything.
- ✅ **Split by module and toolchain**, so quests run in parallel once tools and dispatch land. The driver and kla modules pass on Windows today and need no quest.

Measured on this epic's Windows 11 host on 2026-12-05 at `23b1338a`, without SSH. The host has WinGet's Git Bash, just, rustup (MSVC), Python 3.13, Node 24, Bun, LLVM, shellcheck, shfmt and quest 0.36.0, plus cargo-shear, cargo-sort, cargo-nextest and mbx.

| Module | Result on Windows | Cause | Quest |
|---|---|---|---|
| lint | fails at its first step | `actionlint`, `taplo` and `nixfmt` are missing. WinGet's shfmt 3.15.0 reformats `sh/dispatch.sh`. `python3` is the Windows Store stub | fixed by [#1438](https://github.com/kixel-ai/rust2/pull/1438) |
| quest | `quest check` flags every `.claude/skills` stub | the host's quest is 0.36.0, but `flake.lock` pins 0.37.0 | fixed by `mise.windows.toml` |
| sh | `dispatch.test.py` hangs, at 13 s a test before that | the tests build `PATH` with `:` and leave lane loops behind on timeout | fixed by [#1438](https://github.com/kixel-ai/rust2/pull/1438) |
| package | 13 of 157 tests error | `deno`, `go` and `dotnet` are missing, and a Swift test assumes `/` | fixed by `mise.windows.toml` and [#1439](https://github.com/kixel-ai/rust2/pull/1439) |
| release | passes once `cargo-semver-checks` is on `PATH` | the dev shell's `cargo-semver-checks`, which 47 plan tests run | fixed by `mise.windows.toml` |
| kla | passes in 6 s | | none |
| driver | passes in 19 s, warm | | none |
| ffi | the check refuses, and the tests hang | rust2-ir's stable check reads the root's nightly `rustc`. 18 `api_*` fixtures time out at 600 s together, though `api_c` alone fails in 50 s with `cc is not on PATH`. `lock` compares `\` paths with `/`. `moq-c` needs `cc` | fixed by [#1445](https://github.com/kixel-ai/rust2/pull/1445), but for the language quests' fixtures |
| ts | its lint and tests fail | `tsc` is missing. `ts/tests/fixtures.rs` uses `std::os::unix`. `scratch` is dead code on Windows | fixed by [#1444](https://github.com/kixel-ai/rust2/pull/1444), after which `just ts test` takes 198 s warm, against Linux's 182 s |
| lean | can't run | `nix develop .#lean` | refused by [#1438](https://github.com/kixel-ai/rust2/pull/1438) |

`quest gate` can't spawn a shebang script on Windows (`EFTYPE`). Use `quest gate bash sh/dispatch.sh ...` or `quest gate just ...`, as [kixel-ai/quest#1444](https://github.com/kixel-ai/quest/issues/1444) tracks.

## Related

- [Cross-platform rust2-ts spike](/quest/m2/ts-release/cross-platform-spike.md) - its rust2-ts path fixes landed in [#1444](https://github.com/kixel-ai/rust2/pull/1444)
