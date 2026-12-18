#!/usr/bin/env bash
# Measure what vango-driver's unit-test overlay saves on one workspace crate: the compile CPU
# `vango` reports with plain rustc ("stock") and with the driver on PATH ("dedup"), alternating
# runs, dependencies fresh, on the nightly toolchain. Each run prints `<scenario> <mode> <CPU-s>`:
#   test      `vango test --no-clippy --no-run`, the crate's lib and unit-test units cold
#   test-bin  the same with only the unit-test unit cold: stock `--test` against the overlay
#   build     `vango build`, the lib cold: stock rustc against the driver's `lib` mode
# Cold units lose their outputs, stamps, and incremental state; vango runs without a daemon.
# Usage, from anywhere inside the dev shell:
#   vango-dedup.sh <package> <crate_name> <runs> [--manifest-path <Cargo.toml>]
# e.g. `vango-dedup.sh rust2-ir rust2_ir 5`, or `vango-dedup.sh rust2-ts rust2_ts 3 --manifest-path nightly/Cargo.toml`.
set -euo pipefail

pkg=$1 crate=$2 runs=$3
shift 3
root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
scratch=$root/.tmp/vango-dedup
nightly=${RUST2_TOOLCHAIN:?run inside the dev shell, which names the nightly toolchain}/bin
cargo build --manifest-path "$root/Cargo.toml" --locked -q -p vango
PATH="$nightly:$PATH" cargo build --manifest-path "$root/nightly/Cargo.toml" --locked -q -p vango-driver
target=$(cargo metadata --manifest-path "$root/Cargo.toml" --format-version 1 --no-deps | jq -r .target_directory)
driver_target=$(cargo metadata --manifest-path "$root/nightly/Cargo.toml" --format-version 1 --no-deps | jq -r .target_directory)
mkdir -p "$scratch/driver"
ln -sf "$driver_target/debug/vango-driver" "$scratch/driver/vango-driver"

# Usage: vango <mode> <vango args...>
vango() {
    local mode=$1 path=$nightly:$PATH
    shift
    [[ $mode == dedup ]] && path=$scratch/driver:$path
    (cd "$root" && PATH=$path CARGO_TARGET_DIR="$scratch/target-$mode" "$target/debug/vango" "$@" --no-cache "${manifest[@]}" -p "$pkg" 2>&1)
}
manifest=("$@")
cpu() { grep -oE 'ran using [0-9.]+ CPU-s' | grep -oE '[0-9.]+'; }
# Usage: wipe <mode> <glob>: the crate's outputs matching the glob, with their stamps and incremental state.
wipe() {
    local dir=$scratch/target-$1/vango/debug file meta
    for file in "$dir"/deps/$2; do
        [[ -e $file ]] || continue
        meta=${file##*/}
        meta=${meta#lib}
        meta=${meta#"$crate"-}
        meta=${meta%%.*}
        rm -rf "$dir/.fingerprint/$meta.json" "$dir/incremental/vango-$meta-"* "$dir"/deps/*"$crate-$meta"*
    done
}

for mode in stock dedup; do
    vango $mode test --no-clippy --no-run >/dev/null
    vango $mode build >/dev/null
done
for _ in $(seq "$runs"); do
    for mode in stock dedup; do
        wipe $mode "*$crate-*"
        seconds=$(vango $mode test --no-clippy --no-run | cpu)
        echo "test $mode $seconds"
    done
    for mode in stock dedup; do
        # The unit-test binary is the crate's one output without an extension.
        for file in "$scratch/target-$mode/vango/debug/deps/$crate"-*; do
            [[ ${file##*/} == *.* ]] || wipe $mode "${file##*/}"
        done
        seconds=$(vango $mode test --no-clippy --no-run | cpu)
        echo "test-bin $mode $seconds"
    done
    for mode in stock dedup; do
        wipe $mode "lib$crate-*.rlib"
        seconds=$(vango $mode build | cpu)
        echo "build $mode $seconds"
    done
done
