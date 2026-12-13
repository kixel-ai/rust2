#!/usr/bin/env bash
set -euo pipefail
for tool in bun chromium firefox wasm2js; do
    command -v "$tool" >/dev/null || {
        echo "$tool is missing: run this in the bench shell, nix develop .#bench" >&2
        exit 1
    }
done
src=$1
shift
# The translators, built as a consumer installs them, rust2-ts's launcher with its driver;
# bench/build.ts times each route's build with them.
cargo build --locked --quiet --release --bins
cargo build --locked --quiet --release --manifest-path ../../ffi/Cargo.toml
cargo build --locked --quiet --manifest-path fixtures/Cargo.toml --target-dir ../target --package codec-fixture --example bench --release
cargo build --locked --quiet --manifest-path fixtures/Cargo.toml --target-dir ../target --package task-fixture --example handoff --release
# moq's hand-written TS imports its npm dependencies; its postinstall builds libav.
(cd "$src" && bun install --frozen-lockfile --ignore-scripts --filter @moq/net)
# rust2-ffi's export builds with the checkout's rust2-std, as xtask's do.
RUST2_STD="$PWD/../../ffi/std" bun bench/main.ts --rust2-ts ../target/release/rust2-ts --rust2-ffi ../target/release/rust2-ffi --moq "$src" --out target/bench \
    --native ../target/release/examples/bench --task-native ../target/release/examples/handoff "$@"
