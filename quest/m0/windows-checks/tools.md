# [M] Pin the dev shells' tools for Windows in mise

## Goal

On a Windows host with `mise`, `mise install` at the repository root gets every tool the merge queue's `nix develop` shell gives `just ci`, at the same versions. `mise exec -- quest gate just ci` finds them all. A lint fails when a pinned version drifts from the flake's. On Linux and macOS nothing changes: Nix stays the source of truth, and mise is never required.

## Plan

- Add a Windows-only mise config at the root. One option is `mise.windows.toml` selected by `MISE_ENV=windows`; plain `mise.toml` with an `os` filter per tool is another. Pick whichever keeps a Linux mise user's `cd` inert, and note the choice in the PR. Its `[env]` sets `RUST2_TOOLS=mise`, which [dispatch](/quest/m0/windows-checks/dispatch.md) reads to know it runs inside the pinned environment.
- Pin what `just ci` and the module recipes call, at the versions `nix develop` prints, preferring mise core tools, then aqua or GitHub-release backends, then `npm:`, `pipx:` or `cargo:` backends. Use mise's lockfile with checksums.
  - lint: actionlint, shfmt (WinGet's 3.15.0 reformats `sh/dispatch.sh` differently from the flake's), shellcheck and taplo.
  - release: cargo-semver-checks, which `releaseTools` gives the dev shell and the release plan tests, `ffi/release/std.py --release`, and `ffi/release/test_std.py`'s `Api` cases run.
  - quest, at `flake.lock`'s revision. The host's 0.36.0 flags every `.claude/skills` stub that 0.37.0 wrote.
  - Python, so that `python3` resolves to the pin rather than the Windows Store stub. Also mypy and pyright, plus the free-threaded and 3.15 interpreters the ffi Python lanes read by env var.
  - Node, TypeScript (`tsc`), esbuild, Deno, Bun and wasm-bindgen-cli 0.2.129.
  - Go, .NET SDK 10, a JDK with Kotlin and the two jars `ffiTools.kotlin` fetches, and Dart.
  - Swift only if [ffi-swift](/quest/m0/windows-checks/ffi-swift.md) finds a pinned Windows toolchain that works.
  - The inputs the dev shells pass outside `PATH`, set in the mise `[env]`:
    - `NETSTANDARD_REF`, which the default C# fixture reads;
    - `RUST2_CLANG`, which names Clang 23's `clang++` for the C wasm header and C++ lifetime checks.
    `RUST2_TS_SYSROOT`, the driver shells' prebuilt MIR sysroot, is a Nix build and stays unset on Windows. ts and ffi then build std from source, the path the nightly's "Fixtures without the sysroot" step already exercises.
  - Leave out nixfmt and Lean, which have no native Windows build. Dispatch refuses the lanes that need them.
- **Drift lint**: give `flake.nix` an output listing each mirrored tool's version, and compare it with the mise config in a lint step of its own. Run it where Nix is, which includes the merge queue. On Windows, dispatch refuses it when `flake.lock`, `flake.nix` or the mise config changed. `sh/check-toolchains.py` keeps comparing the Rust pins without Nix, so that check still runs on every host.
- Exclusions such as nixfmt and Lean live in that one lint as named exceptions with a reason, so each refusal has one source.
- Document the Windows entry point (`mise exec -- quest gate just ci`) next to the Nix one in `CONTRIBUTING.md` and the root `AGENTS.md`.
- Measure a cold `mise install` (time and disk), and a warm `just ci` on a lint-only diff, before and after.

## Hosts

- windows - installs and runs the Windows tool set.

## Waiting

- kixel-ai/dotfiles: [kixel-ai/dotfiles#642](https://github.com/kixel-ai/dotfiles/issues/642) installs `mise` machine-wide through `windows/configuration.winget`. Check that `mise --version` works in a new Git Bash on the Windows host.
