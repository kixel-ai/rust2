#!/usr/bin/env bash
# Measure moq-relay's relink under one vango build: a cold `vango build -p moq-relay`, then three body
# edits of moq-relay's main.rs, each rebuilding with every other action fresh, so the edits' CPU is the
# bin crate's compile and its link. Run it once per vango to compare, from anywhere in the dev shell,
# against a moq checkout at corpus.toml's pin with its crates fetched (`cargo fetch --locked`).
# Usage: vango-relink.sh MOQ-CHECKOUT VANGO LABEL. Builds into MOQ-CHECKOUT/target-LABEL, and prints
# user+system CPU and wall seconds per step and what the binary loads.
set -euo pipefail

src=$(cd "$1" && pwd) vango=$(realpath "$2") label=$3
export CARGO_TARGET_DIR=$src/target-$label
main=rs/moq-relay/src/main.rs
TIMEFORMAT='%U %S %R'
cd "$src"
git checkout -q -- "$main"
trap 'git checkout -q -- "$main"' EXIT

step() {
    local name=$1 u s r
    read -r u s r < <({ time "$vango" build -p moq-relay --no-cache >/dev/null 2>"$CARGO_TARGET_DIR.$name.log"; } 2>&1)
    awk -v l="$label" -v n="$name" -v u="$u" -v s="$s" -v r="$r" \
        'BEGIN { printf "%s %s cpu=%.2f wall=%.2f\n", l, n, u + s, r }'
    tail -1 "$CARGO_TARGET_DIR.$name.log"
}

step cold
for i in 1 2 3; do
    sed -i "0,/^#\[tokio::main\]/s//#[allow(dead_code)]\nconst EDIT_$i: u32 = $i;\n#[tokio::main]/" "$main"
    step "edit$i"
done
relay=$CARGO_TARGET_DIR/vango/debug/moq-relay
"$relay" --help >/dev/null
readelf -d "$relay" | grep -E 'NEEDED.*libvango-3p|RUNPATH' || true
