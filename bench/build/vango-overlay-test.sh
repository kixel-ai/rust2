#!/usr/bin/env bash
# Exercise the real driver and Vango together on the benchmark's toolchain.
# The unit test and downstream test share a binary but can see different cfgs.
set -euo pipefail

vango=$1
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
cd "$dir"
mkdir -p hub/src app/src
cat >Cargo.toml <<'TOML'
[workspace]
members = ["hub", "app"]
resolver = "3"
TOML
cat >hub/Cargo.toml <<'TOML'
[package]
name = "hub"
version = "0.1.0"
edition = "2024"

[lib]
doctest = false
TOML
cat >app/Cargo.toml <<'TOML'
[package]
name = "app"
version = "0.1.0"
edition = "2024"

[dependencies]
hub = { path = "../hub" }
TOML
cat >app/src/main.rs <<'RS'
fn main() { println!("consumer {}", hub::value()); }
#[test] fn downstream() { main(); }
RS
cat >hub/src/lib.rs <<'RS'
mod inner;
pub fn value() -> u32 { inner::Value(5).get(2) }
#[test] fn local() { println!("library {}", value()); }
RS
cargo generate-lockfile --offline

check() {
    cat >hub/src/inner.rs <<RS
pub(super) struct Value(pub(super) u32);
impl Value {
    pub(super) fn get(&self, n: u32) -> u32 {
        if n == 0 { self.0 + $1 } else { self.get(n - 1) + 1 }
    }
}
RS
    cargo test --offline -- --nocapture >cargo.log
    "$vango" test --no-cache -v -- --nocapture >vango.log 2>build.log || {
        cat build.log vango.log >&2
        exit 1
    }
    grep -E '^(library|consumer) [0-9]+$' cargo.log | sort >expected
    grep -E '^(library|consumer) [0-9]+$' vango.log | sort >actual
    diff -u expected actual
    grep -F "$2" build.log || {
        cat build.log >&2
        exit 1
    }
}

check 1 'actions'
check 2 'Reusing test overlay of hub'
grep -E 'Overlay .*inner.rs:[0-9]+ get in' build.log
jq -e 'length == 2 and all(.[]; (.applied_patch_digests | length) == 1)' target/vango/debug/vango-tests.json
check 2 'Reusing test overlay of hub'
check 'if cfg!(test) { 100 } else { 3 }' 'independent test build'
# The previous stock fallback still has the synthetic edge. It must not be reused.
check 4 'independent test build'
