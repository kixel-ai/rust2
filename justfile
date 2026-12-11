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
    @exec {{ quote(just_executable()) }} --justfile {{ quote(source_directory() / "ts/justfile") }} "$@"

# Run an FFI exporter recipe.
[no-cd, positional-arguments]
ffi *args:
    @exec {{ quote(just_executable()) }} --justfile {{ quote(source_directory() / "ffi/justfile") }} "$@"

# Run a model checker recipe.
[no-cd, positional-arguments]
kla *args:
    @exec {{ quote(just_executable()) }} --justfile {{ quote(source_directory() / "kla/justfile") }} "$@"

# Run a dev-erased collections recipe.
[no-cd, positional-arguments]
lite *args:
    @exec {{ quote(just_executable()) }} --justfile {{ quote(source_directory() / "lite/collections/justfile") }} "$@"

# Run a workspace release recipe.
[no-cd, positional-arguments]
release *args:
    @exec {{ quote(just_executable()) }} --justfile {{ quote(source_directory() / "release/justfile") }} "$@"

# Run a compiler driver recipe.
[no-cd, positional-arguments]
driver *args:
    @exec {{ quote(just_executable()) }} --justfile {{ quote(source_directory() / "driver/justfile") }} "$@"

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

# Apply formatters without changing program behavior.
fix:
    shfmt -w bench/*/*.sh sh/*.sh
    taplo format
    nixfmt flake.nix
    cargo shear --fix
    cargo sort --workspace --no-format
    cargo fmt --manifest-path ffi/runtime/std/Cargo.toml
    cargo shear --fix ffi/runtime/std
    cargo sort --no-format ffi/runtime/std
    just ts fix
    just ffi fix
    just driver fix
    just kla fix
    just lite fix
    just release fix
