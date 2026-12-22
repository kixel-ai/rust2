#!/usr/bin/env bash
# Check a foreign runner: `vango test` through it must report each case as `cargo test` does, for
# passing and failing batches, and must see results while the tests still run.
# Usage: check.sh <vango> <triple> <runner command>
#        check.sh <vango> <triple> --cross
set -euo pipefail

vango=$(realpath "$1")
triple=$2
runner=$3
parity=$(cd "$(dirname "${BASH_SOURCE[0]}")/../../bench/build" && pwd)/vango-parity.py
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
mkdir -p "$scratch/src/bin" "$scratch/tests"
cd "$scratch"
printf '[package]\nname = "probe"\nversion = "0.1.0"\nedition = "2024"\n[lib]\ndoctest = false\n[features]\nfail = []\n[workspace]\n' >Cargo.toml
# A binary gives the runner a variable whose name has a hyphen, CARGO_BIN_EXE_probe-bin.
echo 'fn main() {}' >src/bin/probe-bin.rs
echo '#[test] fn binary() { assert!(!env!("CARGO_BIN_EXE_probe-bin").is_empty()); }' >tests/cli.rs
cat >src/lib.rs <<'RUST'
#![cfg(test)]
use std::{env, thread::sleep, time::Duration};

#[test]
fn target() {
    println!("ran on {}-{}", env::consts::ARCH, env::consts::OS);
}
#[test]
#[should_panic(expected = "it's \"quoted\"")]
fn panics() {
    panic!("it's \"quoted\" $HOME");
}
#[test]
#[ignore = "by design"]
fn ignored() {
    unreachable!();
}
// Together these outlast the timeout below, so they pass only if each result arrives as it happens.
#[test]
fn live_1() {
    sleep(Duration::from_secs(2));
}
#[test]
fn live_2() {
    sleep(Duration::from_secs(2));
}
#[test]
fn live_3() {
    sleep(Duration::from_secs(2));
}
#[test]
fn live_4() {
    sleep(Duration::from_secs(2));
}
// Selected only under Vango: a runner that drops the variable would fall back to stock libtest.
#[test]
#[ignore = "vango"]
fn private_stream() {
    assert!(env::var_os("VANGO_EVENTS").is_some());
}
#[test]
#[ignore = "vango"]
fn hangs() {
    sleep(Duration::from_secs(3600));
}
#[cfg(feature = "fail")]
#[test]
fn fails() {
    println!("failure detail");
    assert_eq!(1, 2);
}
#[cfg(feature = "fail")]
#[test]
fn z_aborts() {
    std::process::abort();
}
RUST

if [[ $runner == --cross ]]; then
    cargo=(cross test --no-fail-fast --target "$triple")
    run=("$vango" test --cross --target "$triple")
else
    name=$(tr 'a-z-' 'A-Z_' <<<"$triple")
    export "CARGO_TARGET_${name}_RUNNER=$runner"
    cargo=(cargo test --no-fail-fast --target "$triple")
    # One job, so a batch holds every case.
    run=("$vango" test --no-cache --all-tests -j1 --timeout 6s --target "$triple")
fi

die() {
    cat vango.log >&2
    exit 1
}

compare() {
    local label=$1 cargo_status=0 vango_status=0
    shift
    "${cargo[@]}" "$@" >cargo.log 2>&1 || cargo_status=$?
    "${run[@]}" "$@" >vango.log 2>&1 || vango_status=$?
    if ! python3 -I "$parity" --diff diff cargo.log "$cargo_status" vango.log "$vango_status"; then
        cat cargo.log vango.log diff >&2
        exit 1
    fi
    echo "$label: matches Cargo (exit $cargo_status and $vango_status)"
}

compare passing
grep -E '^test ' vango.log
# libtest aborts with the process, so Cargo never reports this case.
compare failing --features fail -- --skip z_aborts
grep -q 'failure detail' vango.log
if [[ $runner != --cross ]]; then
    "${run[@]}" -- --ignored --exact private_stream >vango.log 2>&1 || die
    grep -q '^test private_stream .* ok$' vango.log || die
    echo "event stream: private and live"
    # An uncaptured case runs alone and keeps libtest's own output.
    "${run[@]}" -- --nocapture target >vango.log 2>&1 || die
    grep '^ran on ' vango.log || die
    status=0
    "${run[@]}" --features fail -- z_aborts target >vango.log 2>&1 || status=$?
    ((status == 1)) || die
    grep -q '^test z_aborts \.\.\. FAILED$' vango.log || die
    grep -q '^test target \.\.\. ok$' vango.log || die
    echo "abort: reported against its own case"
    status=0
    "${run[@]}" -- --include-ignored --exact hangs target >vango.log 2>&1 || status=$?
    ((status == 1)) || die
    grep -q '^test hangs \.\.\. FAILED$' vango.log || die
    grep -q '^timed out after 6s' vango.log || die
    grep -q '^test target \.\.\. ok$' vango.log || die
    echo "hang: timed out alone"
fi
