#!/usr/bin/env bash
set -euo pipefail
dir=$PWD/.tmp/views
mkdir -p "$dir"
cp bench/ffi/views/lib.rs "$dir/"
cat > "$dir/Cargo.toml" <<'TOML'
[workspace]
[package]
name = "views"
version = "0.0.0"
edition = "2024"
[lib]
path = "lib.rs"
TOML
RUST2_STD=$PWD/ffi/std just ffi run --manifest-path "$dir/Cargo.toml" --out "$dir/out"
cargo build --manifest-path "$dir/out/Cargo.toml" --release --features c --target-dir "$dir/build"
