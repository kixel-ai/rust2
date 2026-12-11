#!/usr/bin/env bash
# Measure vango-shim on the vango workspace: uncached, cold through the shim, a fresh worktree, and a clean
# rebuild in the same worktree, each with a private daemon. Run from anywhere inside the dev shell.
set -euo pipefail

vango=$(cd "$(dirname "$0")/../../vango" && pwd)
scratch=$(git -C "$vango" rev-parse --show-toplevel)/.tmp/shim-bench
cargo=$(dirname "$(readlink -f "$(command -v rustc)")")/cargo
rm -rf "$scratch"
mkdir -p "$scratch"
# vangod refuses a socket directory others can write, whatever the umask.
mkdir -m 700 "$scratch/run"
cargo build --manifest-path "$vango/Cargo.toml" --release --locked -q -p vango-shim -p vangod
coproc daemon { exec "$vango/target/release/vangod" --socket "$scratch/run/vango.sock" serve --directory "$scratch/store"; }
# shellcheck disable=SC2154 # coproc sets daemon_PID.
trap 'kill "$daemon_PID"' EXIT
read -r ready <&"${daemon[0]}"
[[ $ready == ready ]]

while IFS= read -r -d '' file; do
    for wt in a b; do
        mkdir -p "$scratch/$wt/$(dirname "$file")"
        cp "$vango/$file" "$scratch/$wt/$file"
    done
done < <(git -C "$vango" ls-files -z)

# Usage: build <label> <worktree> <wrapper>
build() {
    # Cargo's own environment, as an outer cargo or cache shim set it, would change what it builds.
    local unset=()
    while IFS= read -r name; do
        unset+=(-u "$name")
    done < <(env | grep -oE '^(CARGO|RUSTC|MBX)[A-Z_]*' || true)
    env "${unset[@]}" RUSTC_WRAPPER="$3" XDG_RUNTIME_DIR="$scratch/run" XDG_CACHE_HOME="$scratch/xdg" \
        /usr/bin/time -f "$1: wall %es user %Us sys %Ss" \
        "$cargo" build --workspace --all-targets --locked -q --manifest-path "$scratch/$2/Cargo.toml"
}

shim=$vango/target/release/vango-shim
build uncached a ""
rm -rf "$scratch/a/target"
build "cold shim" a "$shim"
build "fresh worktree" b "$shim"
rm -rf "$scratch/b/target"
build "clean rebuild" b "$shim"
"$vango/target/release/vangod" --socket "$scratch/run/vango.sock" stats
