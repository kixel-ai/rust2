#!/usr/bin/env bash
# Exercise the installed packages from outside the checkout with a cold, offline cache.
set -euo pipefail
vango=$(realpath "$1")
vm=$(realpath "$2")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

# vm carries a toolchain, so its closure proves the pattern still names one.
toolchains='^/nix/store/[a-z0-9]+-(rust|rustc|cargo)-'
nix-store --query --requisites "$vm" >closure
grep -qE "$toolchains" closure
nix-store --query --requisites "$vango" >closure
if grep -E "$toolchains" closure; then
    echo "the vango package's closure carries the Rust toolchain paths above" >&2
    exit 1
fi

unset RUST2_TOOLCHAIN RUST2_SYSROOT VANGO_VM CARGO_HOME RUSTC RUSTC_WRAPPER CARGO_TARGET_DIR
export HOME=$work XDG_CACHE_HOME=$work/cache CARGO_NET_OFFLINE=true
mkdir src bin
printf '[package]\nname="sample"\nversion="0.1.0"\nedition="2024"\n[lib]\ndoctest=false\n' >Cargo.toml
echo '#[test] fn passes() { assert_eq!(2 + 2, 4); }' >src/lib.rs
cargo generate-lockfile --offline

export PATH="$vango/bin:$PATH"
if command -v rust2-vm; then
    echo "a rust2-vm already on PATH hides the missing-driver check" >&2
    exit 1
fi
vango test --no-cache
if vango test --no-cache --mir >log 2>&1; then exit 1; fi
grep 'no paired rust2-vm and none on PATH' log

export PATH="$vm/bin:$PATH"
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
RUST2_TOOLCHAIN=/missing rust2-vm --print-mir-toolchain >handshake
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
