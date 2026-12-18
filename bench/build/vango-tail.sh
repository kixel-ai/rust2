#!/usr/bin/env bash
# Run in the build-experiments shell on quiet Linux with a delegated user scope.
set -euo pipefail
cd "$(dirname "$0")/../.."
base=.tmp/vango-bench/cold-pairs
host=$(rustc -vV | sed -n 's/^host: //p')
mkdir -p .tmp
sysroot=$(rustc --print sysroot)
out=$(mktemp -d .tmp/tails.XXXXXX)
echo "Results in $out"
for linker in lld gnu; do
    case $linker in
        lld) export RUSTFLAGS="-C link-arg=-B$sysroot/lib/rustlib/$host/bin/gcc-ld -C link-arg=-fuse-ld=lld" ;;
        gnu) export RUSTFLAGS="-C linker-features=-lld -C link-arg=-fuse-ld=bfd" ;;
    esac
    systemd-run --user --scope --quiet --collect -p Delegate=yes -- bench/build/vango.sh --cold-pairs 10 --count rust2 moq
    mkdir "$out/$linker"
    for corpus in rust2 moq; do
        mv "$base/$corpus" "$out/$linker/"
        python3 -I bench/build/vango-tail.py --count "$corpus" "$out/$linker/$corpus" >"$out/$linker/$corpus.json"
        jq .median_min_max "$out/$linker/$corpus.json"
    done
done
