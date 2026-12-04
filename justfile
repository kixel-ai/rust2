set shell := ["bash", "-euo", "pipefail", "-c"]

# Each module names its file, so loading this one lists no project's directory.

# The TypeScript driver, in the nightly workspace: `just ts <recipe>`.
mod ts 'ts/justfile'

# The C exporter, in the nightly workspace: `just ffi <recipe>`.
mod ffi 'ffi/justfile'

# The Go translator, in the nightly workspace: `just go <recipe>`.
mod go 'go/justfile'

# The model checker, its own workspace on moq's stable toolchain: `just kla <recipe>`.
mod kla 'kla/justfile'

# The workspace release planner, its own workspace on the repo's stable toolchain: `just release <recipe>`.
mod release 'release/justfile'

# The drivers' shared front end, in the nightly workspace: `just driver <recipe>`.
mod driver 'driver/justfile'

# List the available development commands.
default:
    @just --list

# Lint what the branch changed since BASE: the merge group's base, or origin/main locally.
check $BASE="":
    sh/dispatch.sh check "$BASE"

# Run what the merge queue runs: lint, then test, what the branch changed since BASE.
ci $BASE="":
    sh/dispatch.sh ci "$BASE"

# Print the modules `just ci` selects for the branch's changes since BASE.
ci-select $BASE="":
    sh/dispatch.sh ci "$BASE" --query

# Lint and test every module, as the nightly does.
gate:
    sh/dispatch.sh ci --all

# Test what the branch changed since BASE.
test $BASE="":
    sh/dispatch.sh test "$BASE"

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
    just go fix
    just driver fix
    just kla fix
    just release fix
