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
    "$vango" test --no-clippy --no-cache -v -- --nocapture >vango.log 2>build.log || {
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
check 'if ::std::cfg!(test) { 100 } else { 3 }' 'independent test build'
# The previous stock fallback still has the synthetic edge. It must not be reused.
check 4 'independent test build'

# Stock --test still needs the library patch through a dev-dependency.
printf '\n[dev-dependencies]\napp = { path = "../app" }\n' >>hub/Cargo.toml
echo 'pub fn via() -> u32 { hub::value() }' >app/src/lib.rs
cat >hub/src/lib.rs <<'RS'
pub fn value() -> u32 { if ::std::cfg!(test) { 7 } else { 3 } }
#[test] fn local() { println!("consumer {}", app::via()); }
RS
cargo generate-lockfile --offline
"$vango" test --no-clippy --no-cache -p hub
sed -i 's/else { 3 }/else { 8 }/' hub/src/lib.rs
"$vango" test --no-clippy --no-cache -v -p hub -- --nocapture >vango.log 2>build.log
cargo test --offline -p hub -- --nocapture >cargo.log
grep -F 'consumer 8' cargo.log
grep -F 'consumer 8' vango.log
grep -F 'functions redirected' build.log

build_app() {
    "$vango" build --no-cache -v -p app 2>build.log || {
        cat build.log >&2
        exit 1
    }
    grep -F "$1" build.log || {
        cat build.log >&2
        exit 1
    }
    cargo build --offline -p app
    for target in target/debug target/vango/debug; do
        RUST_BACKTRACE=1 "$target/app" >"$target/out" 2>"$target/err"
        grep -E 'hub/src/lib.rs|hub::oops' "$target/err" | sed -E 's/\([0-9]+\) panicked/panicked/' >>"$target/out"
        grep -F 'hub::oops' "$target/out"
    done
    diff -u target/debug/out target/vango/debug/out
}

cat >app/src/main.rs <<'RS'
fn main() {
    println!("consumer {}", hub::value());
    assert!(std::panic::catch_unwind(hub::oops).is_err());
}
RS
cat >hub/src/lib.rs <<'RS'
trait Read { fn read(&self) -> u32; }
struct X;
impl Read for X { fn read(&self) -> u32 { 12 } }
pub async fn later() -> u32 { 1 }
/// ```
/// assert_eq!(hub::value(), 14);
/// ```
pub fn value() -> u32 { X.read() + 1 }
pub fn oops() { ::std::println!("{}:{}", ::std::file!(), ::std::line!()); ::std::panic!("first"); }
RS
build_app 'actions'
sed -i 's/first/second/' hub/src/lib.rs
build_app 'Overlay '
grep -F 'second' target/vango/debug/err
sed -i 's/second/first/; s/{ 12 }/{ 13 }/' hub/src/lib.rs
build_app 'Recompiled hub'
grep -F 'functions redirected' build.log
sed -i 's/later() -> u32 { 1 }/later() -> u32 { 2 }/' hub/src/lib.rs
build_app 'async fn'
sed -i 's/impl Read for X { fn/impl Read for X { #[inline] fn/' hub/src/lib.rs
build_app 'actions'
sed -i 's/{ 13 }/{ 14 }/' hub/src/lib.rs
build_app '#[inline]'

# Uplift and rustdoc must see the edited archive.
"$vango" build --no-cache
sed -i 's/X.read() + 1/X.read() + 2/' hub/src/lib.rs
"$vango" build --no-cache -v 2>build.log
grep -F 'Recompiled hub' build.log || {
    cat build.log >&2
    exit 1
}
echo 'fn main() { assert_eq!(hub::value(), 16); }' >consumer.rs
rustc consumer.rs --extern hub=target/vango/debug/libhub.rlib
./consumer
sed -i '/^doctest = false/d; /^\[dev-dependencies\]/,$d' hub/Cargo.toml
sed -i 's/X.read() + 2/X.read() + 0/; s/value(), 14/value(), 15/' hub/src/lib.rs
rm app/src/lib.rs
# The baseline doctest is intentionally stale. Compile it only after the body edit.
"$vango" test --no-clippy --no-cache --no-run
sed -i 's/X.read() + 0/X.read() + 1/' hub/src/lib.rs
"$vango" test --no-clippy --no-cache -v 2>build.log
grep -F 'Recompiled hub' build.log || {
    cat build.log >&2
    exit 1
}
cargo test --offline

cat >hub/src/lib.rs <<'RS'
#![deny(unused_imports, dead_code)]
use std::cmp::max;
fn helper() -> u32 { 9 }
pub fn value() -> u32 { max(helper(), 3) }
pub fn oops() {}
RS
"$vango" build --no-cache -p app
sed -i 's/max(helper(), 3)/8/' hub/src/lib.rs
if "$vango" build --no-cache -p app 2>vango.log || cargo build --offline -p app 2>cargo.log; then exit 1; fi
for log in cargo.log vango.log; do
    grep -F 'unused import' "$log"
    grep -E "function .helper. is never used" "$log"
done

# Each baseline uses its import. The edit keeps the same identifiers but
# resolves the call without it, so the whole crate must check the lint.
denied_import() {
    cat >hub/src/lib.rs <<RS
#![deny(unused_imports)]
$1
pub fn value() -> u32 { $2 }
pub fn oops() {}
RS
    cargo build --offline -p app
    "$vango" build --no-cache -p app
    sed -i "s/^pub fn value().*/pub fn value() -> u32 { $3 }/" hub/src/lib.rs
    if cargo build --offline -p app 2>cargo.log; then exit 1; fi
    grep -o "unused import: \`[^\`]*\`" cargo.log >expected
    if "$vango" build --no-cache -v -p app 2>vango.log; then
        cat vango.log >&2
        exit 1
    fi
    grep -o "unused import: \`[^\`]*\`" vango.log >actual
    diff -u expected actual
}

denied_import 'use std::cmp::max;
fn helper() -> u32 { 9 }' 'max(helper(), 3)' '10u32.max(helper())'
denied_import 'mod ext {
    pub trait Positive { fn is_positive(self) -> bool; }
    impl Positive for u32 { fn is_positive(self) -> bool { self > 0 } }
}
use ext::Positive;' '1u32.is_positive() as u32' '1i32.is_positive() as u32'
denied_import 'struct Item<const N: usize>;
mod ext {
    pub trait Code { fn code(self) -> u32; }
    impl Code for super::Item<1> { fn code(self) -> u32 { 1 } }
}
use ext::Code;
impl Item<2> { fn code(self) -> u32 { 2 } }' \
    'Item::<1>.code() + Item::<2>.code()' 'Item::<2>.code() + Item::<2>.code()'
