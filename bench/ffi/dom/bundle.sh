#!/usr/bin/env bash
set -euo pipefail
out=$PWD/.tmp/dom
cp "$out/target/wasm32-wasip1/release/boundary.wasm" "$out/"
esbuild bench/ffi/dom/{page,net,ts,wasm}.ts --bundle --minify --format=esm --target=es2023 --outdir="$out" \
    --alias:net="$1/js/net/src" --alias:translated="$out/ts" --alias:binding="$out/export/web" --alias:@rust2/std="$out/std/web/std.ts"
