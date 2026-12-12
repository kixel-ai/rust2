#!/usr/bin/env bash
# Measure vango-shim on the vango crates of the root workspace: uncached, cold through the shim, a fresh
# worktree, and a clean rebuild in the same worktree, each with a private daemon. Run from anywhere inside
# the dev shell.
set -euo pipefail

root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
scratch=$root/.tmp/shim-bench
packages=(-p vango -p vango-cache -p vango-shim -p vangod)
cargo=$(dirname "$(readlink -f "$(command -v rustc)")")/cargo
rm -rf "$scratch"
mkdir -p "$scratch"
# vangod refuses a socket directory others can write, whatever the umask.
mkdir -m 700 "$scratch/run"
cargo build --manifest-path "$root/Cargo.toml" --release --locked -q -p vango-shim -p vangod
release=$(cargo metadata --manifest-path "$root/Cargo.toml" --format-version 1 --no-deps |
    grep -oE '"target_directory":"[^"]*"' | cut -d'"' -f4)/release
coproc daemon { exec "$release/vangod" --socket "$scratch/run/vango.sock" serve --directory "$scratch/store"; }
# shellcheck disable=SC2154 # coproc sets daemon_PID.
trap 'kill "$daemon_PID"' EXIT
read -r ready <&"${daemon[0]}"
[[ $ready == ready ]]

while IFS= read -r -d '' file; do
    for wt in a b; do
        mkdir -p "$scratch/$wt/$(dirname "$file")"
        cp -P "$root/$file" "$scratch/$wt/$file"
    done
done < <(git -C "$root" ls-files -z)

# Usage: build <label> <worktree> <wrapper>
build() {
    # Cargo's own environment, as an outer cargo or cache shim set it, would change what it builds.
    local unset=()
    while IFS= read -r name; do
        unset+=(-u "$name")
    done < <(env | grep -oE '^(CARGO|RUSTC|MBX)[^=]*' || true)
    # The shim's compiles run in processes Cargo never waits for, so user and sys leave them out under it.
    env "${unset[@]}" RUSTC_WRAPPER="$3" XDG_RUNTIME_DIR="$scratch/run" XDG_CACHE_HOME="$scratch/xdg" \
        /usr/bin/time -f "$1: wall %es user %Us sys %Ss" \
        "$cargo" build "${packages[@]}" --all-targets --locked -q --manifest-path "$scratch/$2/Cargo.toml"
    # The shim uploads after Cargo returns, so the next build waits for this one's results.
    "$release/vangod" --socket "$scratch/run/vango.sock" flush >/dev/null
    "$release/vangod" --socket "$scratch/run/vango.sock" stats | grep -E '^local hits|actions,'
}

shim=$release/vango-shim
build uncached a ""
rm -rf "$scratch/a/target"
build "cold shim" a "$shim"
build "fresh worktree" b "$shim"
rm -rf "$scratch/b/target"
build "clean rebuild" b "$shim"
