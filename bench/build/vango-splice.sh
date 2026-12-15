#!/usr/bin/env bash
# Measures splicing on corpus.toml's moq `edit-sync`: a body edit of moq-net that moq-relay runs, built by
# `vango build -p moq-relay` from this checkout, which splices it into moq-relay, against the vango of BASE
# (the merge base with origin/main by default), which rebuilds what depends on moq-net and links. Each
# timed run goes on until moq-relay runs the edited code, as moq-relay.sh checks.
# Usage: vango-splice.sh [RUNS] (default 5). Results land in .tmp/vango-splice/report.md.
# It enters the build-experiments shell itself.
set -euo pipefail

bench=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$bench/../.." && pwd)
if [[ -z ${RUST2_BENCH_EXPERIMENTS:-} ]]; then
    exec nix develop "$root#build-experiments" --command "$bench/vango-splice.sh" "$@"
fi

# shellcheck source=bench/build/vango-lib.sh
source "$bench/vango-lib.sh"

# Cargo's own environment, as an outer cargo or cache shim set it, would change what either vango builds.
while IFS= read -r name; do
    unset "$name"
done < <(env | grep -oE '^(CARGO|RUSTC|RUSTDOC|RUSTFLAGS|MBX)[^=]*' || true)
# Cargo's own dev defaults, whatever the host's Cargo config turns off: the edited crate compiles
# incrementally, and with debuginfo, which the splice carries too.
export CARGO_INCREMENTAL=1 CARGO_PROFILE_DEV_DEBUG=2

runs=${1:-5}
base=${BASE:-$(git -C "$root" merge-base HEAD origin/main)}
scratch=$root/.tmp/vango-splice
report=$scratch/report.md
ticks=$(getconf CLK_TCK)
daemons=()
rm -rf "$scratch"
mkdir -p "$scratch/base"

cargo build --manifest-path "$root/Cargo.toml" --release --locked -q -p vango
cp "$(cargo metadata --manifest-path "$root/Cargo.toml" --format-version 1 --no-deps | jq -r .target_directory)/release/vango" \
    "$scratch/vango-head"
git -C "$root" archive "$base" | tar -x -C "$scratch/base"
cargo build --manifest-path "$scratch/base/Cargo.toml" --release --locked -q -p vango --target-dir "$scratch/base-target"
cp "$scratch/base-target/release/vango" "$scratch/vango-base"

spec=$(moq_spec)
mapfile -t edit < <(jq -r '.sync[]' <<<"$spec")
{
    echo "# vango splicing on moq's edit-sync, $(date -u +%F)"
    echo
    echo "this checkout against $base, $runs runs each, each until moq-relay runs the edit"
    echo
    echo "| run | instructions (G) | CPU-s | daemon CPU-s | wall s |"
    echo "| --- | ---: | ---: | ---: | ---: |"
} >"$report"

for arm in head base; do
    src=$scratch/$arm/src
    vango=$scratch/vango-$arm
    checkout_moq "$spec" "$src"
    (cd "$src" && cargo fetch --locked -q)
    # Add the marker and build, so each timed run is an edit of a build that has the marker.
    "$bench/edit.sh" "$src/${edit[0]}" "${edit[1]}"
    (cd "$src" && "$vango" build --no-cache -p moq-relay)
    for ((i = 1; i <= runs; i++)); do
        "$bench/edit.sh" "$src/${edit[0]}" "${edit[1]}"
        ran=$scratch/$arm.$i.exercise.json
        # shellcheck disable=SC2016
        measure "$arm $i" sh -c '"$1" build --no-cache -v -p moq-relay && "$2" target/vango "$3" "$4"' sh \
            "$vango" "$bench/moq-relay.sh" "$src/${edit[0]}" "$ran"
        if [[ $arm == head ]]; then
            grep -Eq 'Spliced [0-9]+ into moq_relay-.*: [1-9][0-9]* functions redirected' "$scratch/$arm $i.log" ||
                die "$arm run $i: no functions redirected in moq-relay"
            jq -e 'any(.actions[]; .invocation.args[1] == "moq_net" and .spliced)' "$src/target/vango/.explain/build-dev.json" >/dev/null ||
                die "$arm run $i: moq-net did not splice into moq-relay"
        fi
        [[ $(jq -r .result "$ran") == ok ]] || die "$arm run $i: moq-relay ran $(jq -r .result "$ran") code"
    done
done
