#!/usr/bin/env bash
# Compare two release builds over the same pair of relocated corpora. See README.md.
# Usage: vango-roots.sh <corpora> <before-bin-dir> <after-bin-dir>
set -euo pipefail
bench=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=bench/build/vango-lib.sh
source "$bench/vango-lib.sh"
base=$(realpath "$1")
release=$(realpath "$2")
after=$(realpath "$3")
unset RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER RUSTFLAGS CARGO_ENCODED_RUSTFLAGS
export CARGO_INCREMENTAL=0
scratch=$(mktemp -d "$base/run.XXXXXX")
echo "$scratch"
init_daemons

# A fresh daemon and two empty target directories per arm. Only the corpus and
# compiler contents match across the two layouts.
layout() {
    local dir=$base/$1
    export CARGO_HOME=$dir/cargo RUSTC=$dir/toolchain/bin/rustc
    export CARGO_TARGET_DIR=$dir/${scratch##*/}-$name XDG_CACHE_HOME=$scratch/$arm-xdg
    local bin=$release
    if [[ $arm == after ]]; then bin=$after; fi
    build=("$bin/vango" build --socket "$sockets/$name.sock" -p "$pkg")
    cd "$dir/$project"
}

for project in rust2 moq; do
    pkg=vango-graph
    if [[ $project == moq ]]; then pkg=moq-net; fi
    for arm in before after; do
        name=$arm-$project
        start "$name"
        for side in a b; do
            layout "$side"
            "${build[@]}" -v >"$scratch/$name-$side" 2>&1 || {
                tail -30 "$scratch/$name-$side"
                exit 1
            }
            tail -1 "$scratch/$name-$side"
            test -s "$CARGO_TARGET_DIR/vango/debug/lib${pkg//-/_}.rlib"
        done
    done
    # Prime the producer again after the cross-root restore.
    for i in {0..5}; do
        for arm in before after; do
            name=$arm-$project
            layout a
            TIMEFORMAT="%R"
            { time perf stat --no-scale -x, -e instructions:u -o "$scratch/$name.$i" -- "${build[@]}" 2>"$scratch/$name.$i.summary"; } 2>"$scratch/$name.$i.time"
            cat "$scratch/$name.$i.summary"
            if ((i)); then
                grep -q ' 0 from cache, 0 ran ' "$scratch/$name.$i.summary" || die "$name rebuilt during trial $i"
                printf '%s %s %s s %s instructions\n' "$name" "$i" "$(cat "$scratch/$name.$i.time")" "$(awk -F, '$3 == "instructions:u" {print $1}' "$scratch/$name.$i")"
            fi
        done
    done
    stop_daemons
done
