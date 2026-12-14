#!/usr/bin/env bash
# Run inside the dev shell with quest gate. Compare the same release vango with and without
# its matching nightly driver, on two dedicated copies of the pinned edit-sync corpus.
set -euo pipefail

bench=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$bench/../.." && pwd)
# shellcheck source=bench/build/vango-lib.sh
source "$bench/vango-lib.sh"
scratch=$root/.tmp/vango-overlay
mkdir -p "$scratch"
spec=$(moq_spec)
mapfile -t edit < <(jq -r '.sync[]' <<<"$spec")
nightly=${RUST2_TOOLCHAIN:?run inside the dev shell}/bin
cargo build --locked --release -p vango
vango=$(cargo metadata --no-deps --format-version 1 | jq -r .target_directory)/release/vango
driver=$(
    cd "$root/nightly"
    build_path="${RUST2_CARGO_SHIM:+$RUST2_CARGO_SHIM:}$nightly:$PATH"
    PATH="$build_path" cargo build --locked --release -p vango-driver
    PATH="$build_path" cargo metadata --no-deps --format-version 1 | jq -r .target_directory
)/release
export PATH="$nightly:$PATH" CARGO_PROFILE_DEV_DEBUG=2 CARGO_INCREMENTAL=1 RUST2_BENCH_NIGHTLY="$RUST2_TOOLCHAIN"
unset RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER RUSTC RUSTDOC CARGO_TARGET_DIR
if command -v vango-driver >/dev/null; then die "remove vango-driver from the control PATH"; fi

build() {
    local path=$PATH
    if [[ $1 == overlay ]]; then path="$driver:$path"; fi
    (cd "$scratch/$1" && PATH="$path" "$vango" build -v --no-cache -p moq-relay)
}

PATH="$driver:$PATH" "$bench/vango-overlay-test.sh" "$vango"

for arm in stock overlay; do
    src=$scratch/$arm
    if [[ ! -d $src ]]; then checkout_moq "$spec" "$src"; fi
    [[ $(git -C "$src" rev-parse HEAD) == "$(jq -r .rev <<<"$spec")" ]] || die "wrong corpus in $src"
    (cd "$src" && cargo fetch --locked -q)
    "$bench/run.sh" edit "$src/${edit[0]}" "${edit[1]}"
    build "$arm" 2>"$scratch/$arm.warm.log"
done

for ((i = 1; i <= ${1:-5}; i++)); do
    for arm in stock overlay; do
        src=$scratch/$arm
        run=$scratch/$arm.$i
        "$bench/run.sh" edit "$src/${edit[0]}" "${edit[1]}"
        start=$EPOCHREALTIME
        build "$arm" 2>"$run.build"
        end=$EPOCHREALTIME
        "$bench/moq-relay.sh" "$src/target/vango" "$src/${edit[0]}" "$run.json"
        [[ $(jq -r .result "$run.json") == ok ]] || die "wrong marker in $run.log"
        if [[ $arm == overlay ]]; then
            grep -E 'Overlay .*goaway.rs:[0-9]+ send in ' "$run.build"
        else
            grep 'Recompiled moq_net in ' "$run.build"
        fi
        grep -E 'Spliced [0-9]+ into moq_relay-.*: [1-9][0-9]* functions redirected' "$run.build"
        jq -er '.actions[] | select(.invocation.args[1] == "moq_net" and .spliced) |
            "compiler_cpu_ms=\(.cpu_ns / 1e6)"' "$src/target/vango/.explain/build-dev.json"
        jq -r --argjson start "$start" --argjson end "$end" --arg arm "$arm" \
            '"\($arm) marker=ok total_ms=\((($end - $start + .seconds)*1000) | round)"' "$run.json"
    done
done
