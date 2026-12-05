# [M] Dispatch refuses what the host can't run, and its own modules pass on Windows

## Goal

`sh/dispatch.sh` has one mechanism for a lane the host can't run. It runs every runnable lane, then prints each refused lane with its reason as the run's last lines, and exits 3 when nothing failed but something was refused (still nonzero when something failed). The lint, quest and sh modules pass on Windows under the [pinned tools](/quest/m0/windows-checks/tools.md). Nothing in `just ci` skips a lane silently on any host.

## Plan

- **Refusals**: a lane declares what it needs, as a tool, Nix, or an OS and architecture pair, beside its function, and dispatch checks that before starting it. The run's summary says which lanes the merge queue still has to cover. Apply this to the following:
  - the lean lanes, which need `nix develop .#lean`;
  - `nixfmt`, which now runs only when `flake.nix` changed, since it reads nothing else, and is refused on Windows then;
  - the [tools](/quest/m0/windows-checks/tools.md) drift lint when the flake or mise config changed;
  - `test_ffi_exports`'s surface branch on non-x86_64-Linux hosts, which today prints a note and exits 0. [ffi-harness](/quest/m0/windows-checks/ffi-harness.md) decides whether it becomes portable; until then it is a refusal.
- **Environment check**: on Windows (`uname -s` matching `MINGW*|MSYS*|CYGWIN*`), refuse to start unless `RUST2_TOOLS=mise`, and name `mise exec -- quest gate just ci`. This mirrors the Nix rule for choosing the supported path at setup.
- **jq output**: add `--binary` to the `jq -r` package selectors in `ffi/justfile` and `ts/justfile`, as the driver's already has. Today native jq's CRLF leaves `\r` in Cargo's `-p` arguments, and `just ffi lint` fails on `rust2-ffi\r` ([#1365](https://github.com/kixel-ai/rust2/issues/1365)).
- **sh tests**:
  - `sh/dispatch.test.py` hangs on Windows. `LaneTests.run_ffi` builds `PATH` with `:`, so the stub `just` is never found and the real one runs. `subprocess.run(timeout=60)` then kills only `bash`, so the `bash tests.sh` polling loop lives on and `capture_output` never returns. Use `os.pathsep`, and end the whole process tree on timeout.
  - One `SelectTests` case took 13.1 s here. Measure the suite once it ends, and cut its process spawns if Windows makes it the slowest lane.
  - `sh/coverage.test.py` and the rest of the module must pass too.
- Add a dispatch test for refusals: a refused lane prints its reason, and the run exits 3, or with the failure's status when another lane failed.

## Hosts

- windows - the sh tests and refusals must pass on Windows.

## Required

- [tools](/quest/m0/windows-checks/tools.md) - the lint and quest modules need the pinned actionlint, taplo, shfmt, quest and Python

## Closes

- [#1365](https://github.com/kixel-ai/rust2/issues/1365)

## Related

- [kixel-ai/quest#1444](https://github.com/kixel-ai/quest/issues/1444) - `quest gate` can't spawn a shebang script on Windows; gate `bash sh/dispatch.sh` meanwhile
