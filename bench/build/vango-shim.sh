#!/usr/bin/env bash
# Measure vango-shim on the vango crates of the root workspace: uncached, cold through the shim, a fresh
# worktree, and a clean rebuild in the same worktree, with a private daemon. Run from anywhere in the dev shell.
# On Linux, --pairs N instead rotates uncached/cold order with a clean daemon and target per leg.
set -euo pipefail

if (($#)) && ! [[ $# == 2 && $1 == --pairs && $2 =~ ^[1-9][0-9]*$ && -r /proc/self/stat ]]; then
    echo "usage: $0 [--pairs N (Linux)]" >&2
    exit 2
fi
export LC_ALL=C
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
start_daemon() {
    coproc daemon { exec "$release/vangod" --socket "$scratch/run/vango.sock" serve --directory "$scratch/store"; }
    # shellcheck disable=SC2154 # coproc sets daemon_PID.
    trap 'kill "$daemon_PID"' EXIT
    read -r ready <&"${daemon[0]}"
    [[ $ready == ready ]]
}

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
    local TIMEFORMAT='%R %U %S'
    # Keep Cargo diagnostics on stderr while capturing only Bash's timing report.
    { time env "${unset[@]}" RUSTC_WRAPPER="$3" XDG_RUNTIME_DIR="$scratch/run" XDG_CACHE_HOME="$scratch/xdg" \
        "$cargo" build "${packages[@]}" --all-targets --locked -q --manifest-path "$scratch/$2/Cargo.toml" 2>&3; } 3>&2 2>"$scratch/wall"
    read -r wall user sys <"$scratch/wall"
    echo "$1: wall ${wall}s user ${user}s sys ${sys}s"
    # The shim uploads after Cargo returns, so the next build waits for this one's results.
    time_start=$EPOCHREALTIME
    "$release/vangod" --socket "$scratch/run/vango.sock" flush >/dev/null
    awk -v start="$time_start" -v end="$EPOCHREALTIME" 'BEGIN {printf "flush %.4fs\n", end-start}'
    "$release/vangod" --socket "$scratch/run/vango.sock" stats | grep -E '^local hits|actions,'
}

shim=$release/vango-shim
if [[ ${1:-} == --pairs ]]; then
    ticks=$(getconf CLK_TCK)
    for ((pair = 1; pair <= $2; pair++)); do
        order=(uncached cold)
        if ((pair % 2 == 0)); then order=(cold uncached); fi
        for leg in "${order[@]}"; do
            rm -rf "$scratch"/{a/target,store,xdg,run/vango.sock}
            sync
            start_daemon
            if [[ $leg == cold ]]; then
                build cold a "$shim"
                cold=$wall
            else
                build uncached a ""
                uncached=$wall
            fi
            awk -v hz="$ticks" '{printf "daemon CPU %.3fs\n", ($14+$15)/hz}' "/proc/$daemon_PID/stat"
            pid=$daemon_PID
            kill "$pid"
            trap - EXIT
            wait "$pid" || [[ $? == 143 ]]
        done
        awk -v a="$uncached" -v b="$cold" 'BEGIN {print b/a}' | tee -a "$scratch/ratios"
    done
    sort -n "$scratch/ratios" | awk '{r[NR]=$1} END {
        printf "median %.4fx range %.4fx..%.4fx\n", (r[int((NR+1)/2)]+r[int((NR+2)/2)])/2, r[1], r[NR]
    }'
    exit
fi
start_daemon
build uncached a ""
rm -rf "$scratch/a/target"
build "cold shim" a "$shim"
build "fresh worktree" b "$shim"
rm -rf "$scratch/b/target"
build "clean rebuild" b "$shim"
