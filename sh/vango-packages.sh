#!/usr/bin/env bash
# Exercise the installed pair from outside the checkout with a cold, offline cache.
set -euo pipefail
vango=$(realpath "$1/bin/vango")
vm=$(realpath "$2/bin/rust2-vm")
test "$(realpath "$(dirname "$vango")/../libexec/rust2-vm")" = "$vm"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
unset RUST2_TOOLCHAIN RUST2_SYSROOT VANGO_VM CARGO_HOME RUSTC RUSTC_WRAPPER CARGO_TARGET_DIR
export HOME=$work XDG_CACHE_HOME=$work/cache CARGO_NET_OFFLINE=true
mkdir src bin
ln -s "$vango" bin/vango
printf '[package]\nname="sample"\nversion="0.1.0"\nedition="2024"\n[lib]\ndoctest=false\n' >Cargo.toml
echo '#[test] fn passes() { assert_eq!(2 + 2, 4); }' >src/lib.rs
cargo generate-lockfile --offline
printf '#!/bin/sh\nexit 1\n' >bin/rust2-vm
chmod +x bin/rust2-vm
export PATH="$work/bin:$PATH"
vango test --no-cache --mir >cold 2>&1 || {
    cat cold
    exit 1
}
grep 'tier=mir pass tests=1' cold
grep 'checking std' cold
vango test --no-cache --mir >warm 2>&1 || {
    cat warm
    exit 1
}
grep 'tier=mir pass tests=1' warm
if grep 'checking std' warm; then exit 1; fi
vango test --no-cache
RUST2_TOOLCHAIN=/missing "$vm" --print-mir-toolchain >handshake
for case in protocol toolchain; do
    if [[ $case == protocol ]]; then
        sed 's/"protocol":[0-9]*/"protocol":0/' handshake >reply
    else
        cp handshake reply
    fi
    printf '#!/bin/sh\ncat "%s/reply"\n' "$work" >bin/mismatch
    chmod +x bin/mismatch
    if VANGO_VM=bin/mismatch vango test --no-cache --mir >log 2>&1; then exit 1; fi
    grep "rust2-vm .*$case" log
done
echo '#[test] fn rejected() { let s = String::new(); drop(s); drop(s); }' >>src/lib.rs
if vango test --no-cache --mir >log 2>&1; then exit 1; fi
grep E0382 log
grep 'tier=mir fail tests=0' log
