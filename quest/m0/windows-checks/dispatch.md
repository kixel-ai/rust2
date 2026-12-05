# [M] Dispatch refuses what the host can't run, and its own modules pass on Windows

## Goal

`sh/dispatch.sh` handles a lane, step, or test the host can't run in one way. Whatever runs is reported, and the run's last lines name each refused item with its reason, even after a failure. When nothing failed but something was refused, the run exits 3. Exit 3 is reserved for that case: a failing step or lane that itself exits 3 is reported with its original status and turned into exit 1.

The lint, quest and sh modules pass on Windows under the [pinned tools](/quest/m0/windows-checks/tools.md). Nothing in `just ci` skips silently on any host.

## Plan

- **Declarations.** Next to each check step and test lane, declare what it needs: a tool, Nix, or an OS-and-architecture pair. Steps inside `check_*` functions count too, such as `nixfmt` and the drift lint inside `check_lint`; splitting them into their own functions is one way to do it.
- **Up-front refusals.** Before starting, compute every refusal for the selected modules from these declarations. The EXIT trap prints the list, so a refusal in a later module still shows when an earlier one fails under `set -e`.
- **Refusals finer than a lane.** A module recipe whose tests can't all run on the host, such as `just ffi test` with no Swift, takes its nextest filter and the refused tests' names from the same declaration. A direct `just ffi test` and dispatch then agree, and dispatch prints them with the rest.
- **Initial refusals:**
  - the lean lanes, which need `nix develop .#lean`;
  - `nixfmt`, which today runs on every lint. This plan makes it run only when `flake.nix` or `flake.lock` changed (`flake.lock` pins its binary) and always under `--all` and `--only`, and is refused on Windows in those cases;
  - the [tools](/quest/m0/windows-checks/tools.md) drift lint, when the flake or the mise config changed;
  - the surface branch of `test_ffi_exports`, until [ffi-harness](/quest/m0/windows-checks/ffi-harness.md) makes it portable. Today it prints a note and exits 0 on every host but x86_64 Linux, macOS and aarch64 Linux included.
- **Exit 3 documentation.** In `CONTRIBUTING.md` and the root `AGENTS.md`, say that it means every runnable item passed and the merge queue covers the named ones. An agent records the refusals in the PR's `## Validation` and pushes. It isn't a failure to retry. `quest gate` passes the status through unchanged.
- **Environment check.** On Windows (`uname -s` matching `MINGW*|MSYS*|CYGWIN*`), refuse to start unless `RUST2_TOOLS=mise`, naming `mise exec -- quest gate just ci`. The same mise `[env]` that sets it also sets `NETSTANDARD_REF` and `RUST2_CLANG`, so this one check covers them. This mirrors the Nix rule of choosing the supported path at setup. Run the check after `--query` handling, so `just ci-select` needs no tools.
- **jq selectors.** Add `--binary` to the `jq -r` package selectors in `ffi/justfile` and `ts/justfile`, as the driver's already has. Native jq writes CRLF, which leaves `\r` in Cargo's `-p` arguments, so `just ffi lint` fails on `rust2-ffi\r` ([#1365](https://github.com/kixel-ai/rust2/issues/1365)).
- **sh tests.**
  - `sh/dispatch.test.py` hangs on Windows. `LaneTests.run_ffi` builds `PATH` with `:`, so the stub `just` is never found and the real one runs. `subprocess.run(timeout=60)` then kills only `bash`, leaving the `bash tests.sh` polling loop alive, and `capture_output` never returns. Use `os.pathsep`, and end the whole process tree on timeout.
  - One `SelectTests` case took 13.1 s here. Measure the suite once it ends, and cut its process spawns if Windows makes it the slowest lane.
  - `sh/coverage.test.py` and the rest of the module must pass too.
- **New dispatch tests.** A refused lane prints its reason and the run exits 3, or with the failure's status when another lane failed. A refusal in a module after a failed one is still printed.

## Hosts

- windows - the sh tests and refusals must pass on Windows.

## Required

- [tools](/quest/m0/windows-checks/tools.md) - the lint and quest modules need the pinned actionlint, taplo, shfmt, quest and Python

## Closes

- [#1365](https://github.com/kixel-ai/rust2/issues/1365)

## Related

- [kixel-ai/quest#1444](https://github.com/kixel-ai/quest/issues/1444) - `quest gate` can't spawn a shebang script on Windows; until then, gate `bash sh/dispatch.sh`
