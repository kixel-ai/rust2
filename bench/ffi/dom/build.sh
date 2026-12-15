#!/usr/bin/env bash
set -euo pipefail
src=$PWD/bench/ffi/dom
out=$PWD/.tmp/dom
mkdir -p "$out"
just ts run --config "$src/ts.toml" --manifest-path "$src/Cargo.toml" --out "$out/ts"
export RUST2_STD=$PWD/ffi/std
just ffi run --manifest-path "$src/Cargo.toml" --target wasm32-wasip1 --out "$out/export"
just ffi run --std "$out/std"
CARGO_PROFILE_RELEASE_OPT_LEVEL=s cargo build --locked --release --features web --target wasm32-wasip1 --manifest-path "$out/export/Cargo.toml" --target-dir "$out/target"
just ts moq-pin
cp "$out/target/wasm32-wasip1/release/boundary.wasm" "$out/"
esbuild bench/ffi/dom/{page,net,ts,wasm}.ts --bundle --minify --format=esm --target=es2023 --outdir="$out" \
    --alias:net="$PWD/.work/moq/ts/js/net/src" --alias:translated="$out/ts" --alias:binding="$out/export/web" --alias:@rust2/std="$out/std/web/std.ts"
for browser in chromium firefox; do
    python "$src/run.py" --browser "$browser" --replay-only
    python "$src/run.py" --browser "$browser"
done
