set shell := ["bash", "-euo", "pipefail", "-c"]

# Python for Windows installs `python`; its `python3` is usually the Store's install stub.
python := if os_family() == "windows" { "python" } else { "python3" }

# List the available development commands.
default:
    @just --list

# Open only the requested justfile. Run from the caller's directory so the
# project recipes can still resolve paths relative to it.

# Run a TypeScript driver recipe.
[no-cd, positional-arguments]
ts *args:
    @exec {{ quote(just_executable()) }} --justfile {{ quote(source_directory() / "nightly/ts/justfile") }} "$@"

# Run an FFI exporter recipe.
[no-cd, positional-arguments]
ffi *args:
    @exec {{ quote(just_executable()) }} --justfile {{ quote(source_directory() / "ffi/justfile") }} "$@"

# xtask, the stable Rust crate behind the release, vango, and driver recipes (`just xtask --help`):
# built into a target directory of its own, which no clippy-wrapped build or running test of
# the stable workspace's relinks, then run apart from cargo, from the checkout's root with the
# caller's directory as RUST2_INVOCATION_DIR. Neither sees the caller's cargo context: `$CARGO`
# under mbx's shim names the cargo it chains to, which compiles uncached, and a rustup proxy
# exports the toolchain it ran to everything below it.
xtask_env := "env -u CARGO -u RUSTUP_TOOLCHAIN -u RUSTC_WORKSPACE_WRAPPER -u CARGO_BUILD_WARNINGS"
xtask := xtask_env + " -u CARGO_BUILD_TARGET cargo build --quiet --locked -p xtask --target-dir target/xtask && exec " + xtask_env + " RUST2_INVOCATION_DIR=" + quote(invocation_directory_native()) + " target/xtask/debug/xtask"

# Run an xtask command.
[positional-arguments]
xtask *args:
    @{{ xtask }} "$@"

# Run a local build cache recipe: check, lint, test, or fix.
[positional-arguments]
vango *args:
    @{{ xtask }} vango "$@"

# Run a workspace release recipe: check, lint, test, or fix.
[positional-arguments]
release *args:
    @{{ xtask }} release "$@"

# Run a compiler driver recipe: check, lint, test, fix, or lite.
[positional-arguments]
driver *args:
    @{{ xtask }} driver "$@"

# Lint what the branch changed since BASE: the merge group's base, or origin/main locally.
check $BASE="":
    sh/dispatch.sh check "$BASE"

# Run what the merge queue runs: lint, then test, what the branch changed since BASE.
ci $BASE="":
    sh/dispatch.sh ci "$BASE"

# Print the modules `just ci` selects for the branch's changes since BASE.
ci-select $BASE="":
    sh/dispatch.sh ci "$BASE" --query

# Open the PR promoting SHA (default: origin/main's tip) into release, or print it with --dry-run.
[positional-arguments]
cut *args:
    {{ python }} -I sh/cut.py "$@"

# Lint and test every module.
gate:
    sh/dispatch.sh ci --all

# Test what the branch changed since BASE.
test $BASE="":
    sh/dispatch.sh test "$BASE"

# Move mise.windows.toml's pins to the flake's tool versions and refresh mise.windows.lock.
fix-mise:
    nix eval --json .#toolVersions | nix shell --inputs-from . .#mise nixpkgs#uv --command {{ python }} -I sh/check-mise.py --fix

# Measure Rust build time on the pinned corpus; see bench/build/README.md.
bench *args:
    bench/build/run.sh {{ args }}

# Measure moq's Nix release builds against cargo through mbx; see bench/build/README.md.
bench-nix *args:
    bench/build/nix.sh {{ args }}

# Package moq's wasm32 stand-in for npm and JSR as the nightly's `Binding packages / moq stand-in / web` job does, into OUT, failing over its size alert. Run it in the dev shell: sh/rustup-cargo.sh gives each cargo call the toolchain CI's rustup picks.
standin-web-package out="ffi/.work/standin-web":
    #!/usr/bin/env bash
    set -euo pipefail
    {{ quote(just_executable()) }} ffi standin "" web
    rm -rf {{ quote(out) }}
    shim=$(mktemp -d)
    trap 'rm -rf "$shim"' EXIT
    ln -s "$PWD/sh/rustup-cargo.sh" "$shim/cargo"
    # .github/workflows/nightly.yml's moq-size-limit-percent.
    PATH="$shim:$PATH" RUST2_STD="$PWD/ffi/std" {{ python }} -I ffi/release/package.py web --manifest-path ffi/.work/moq-ffi-web/Cargo.toml --scope kixel-ai --out {{ quote(out) }} --size-limit-percent 95

# Apply formatters without changing program behavior.
fix:
    @{{ xtask }} fix
    just ts fix
    just ffi fix
