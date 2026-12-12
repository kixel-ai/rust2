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

# Run a local build cache recipe.
[no-cd, positional-arguments]
vango *args:
    @exec {{ quote(just_executable()) }} --justfile {{ quote(source_directory() / "vango/justfile") }} "$@"

# Run a workspace release recipe.
[no-cd, positional-arguments]
release *args:
    @exec {{ quote(just_executable()) }} --justfile {{ quote(source_directory() / "release/justfile") }} "$@"

# Run a compiler driver recipe.
[no-cd, positional-arguments]
driver *args:
    @exec {{ quote(just_executable()) }} --justfile {{ quote(source_directory() / "nightly/driver/justfile") }} "$@"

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
    shfmt -w bench/*/*.sh sh/*.sh
    taplo format
    nixfmt flake.nix bench/build/nix.nix
    cargo shear --fix
    cargo sort --workspace --no-format
    cargo shear --fix nightly
    cargo sort --workspace --no-format nightly
    cargo fmt -p rust2-std -p rust2-ir -p rust2-step
    just ts fix
    just ffi fix
    just driver fix
    just release fix
    just vango fix
