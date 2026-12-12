#!/usr/bin/env bash
# Measure moq's web module built with and without `-Ctarget-feature=+simd128`: its size at the
# bench's `opt-level = 3` and the release builder's "s", raw, without custom sections, and
# brotli'd; its SIMD instructions; ts-node's instruction count per case; and each case run once
# on Node, Deno, Bun, Chromium, Firefox, and WebKit, which fails on a module an engine refuses.
# Writes <out>/report.md (bench/ffi/simd128.md's tables).
#
# From the repository root, in the bench shell, x86_64 Linux:
#   quest gate nix develop .#bench --command bench/ffi/simd128.sh [out-dir]
set -euo pipefail
out=$(mkdir -p "${1:-.tmp/simd128}" && cd "${1:-.tmp/simd128}" && pwd)
# Binaryen must be told the features rustc's wasm32 targets emit, as a stripped module has no
# target_features section (ffi/moq/bench/caller/size.ts's FEATURES, plus SIMD).
features=(--enable-bulk-memory --enable-bulk-memory-opt --enable-call-indirect-overlong --enable-multivalue
    --enable-mutable-globals --enable-nontrapping-float-to-int --enable-reference-types --enable-sign-ext --enable-simd)

# The module without custom sections, its names among them, as bench/ffi/README.md's Size
# strips it: every other section's bytes as they are.
strip() {
    python3 -I - "$1" "$2" <<'PY'
import sys

data = open(sys.argv[1], "rb").read()
kept, i = bytearray(data[:8]), 8
while i < len(data):
    start, kind = i, data[i]
    size = shift = 0
    i += 1
    while True:
        byte = data[i]
        i += 1
        size |= (byte & 0x7F) << shift
        shift += 7
        if byte < 0x80:
            break
    i += size
    if kind != 0:
        kept += data[start:i]
open(sys.argv[2], "wb").write(kept)
PY
}

cd ffi
for variant in base simd128; do
    dir=$out/$variant
    rm -rf "$dir"
    mkdir -p "$dir"
    # The target's own rustflags, which reach the exporter's check of the module, so the build
    # stays proven, and the module's build, but not the exporter's host build.
    if [ "$variant" = simd128 ]; then
        export CARGO_TARGET_WASM32_WASIP1_RUSTFLAGS=-Ctarget-feature=+simd128
    else
        unset CARGO_TARGET_WASM32_WASIP1_RUSTFLAGS
    fi
    # Counting builds the opt-level 3 module and ts-program before it counts.
    just count_langs=ts-node count run --out "$dir/count.json" >"$dir/count.log"
    grep -q '("TARGET_FEATURE", "[^"]*simd128' target/export/moq-web/build.rs || [ "$variant" = base ] || {
        echo "simd128.sh: the export's proof does not record simd128" >&2
        exit 1
    }
    cp target/export/moq-web/target/wasm32-wasip1/release/moq.wasm "$dir/moq-o3.wasm"
    CARGO_PROFILE_RELEASE_OPT_LEVEL=s cargo build --locked --quiet --release --manifest-path target/export/moq-web/Cargo.toml \
        --target wasm32-wasip1 --features web --target-dir target/export/moq-web/target-s-simd128
    cp target/export/moq-web/target-s-simd128/wasm32-wasip1/release/moq.wasm "$dir/moq-s.wasm"
    for level in o3 s; do
        strip "$dir/moq-$level.wasm" "$dir/moq-$level.stripped.wasm"
        brotli -q 11 -f "$dir/moq-$level.stripped.wasm" -o "$dir/moq-$level.stripped.wasm.br"
        # Each instruction on a v128 or one of its lane shapes.
        # grep exits 1 on no match, which counts 0; any other failure, wasm-opt's too, stops the run.
        wasm-opt "${features[@]}" --print "$dir/moq-$level.stripped.wasm" |
            { grep -cE '\((v128|i8x16|i16x8|i32x4|i64x2|f32x4|f64x2)\.' || [ $? -eq 1 ]; } >"$dir/moq-$level.simd.txt"
    done
    # One round of each case on each runtime, the module it counted.
    wasm=$dir/moq-o3.wasm
    hooks=$PWD/target/hooks/hooks.node
    RUST2_COUNT=1 node target/bench-ts/export.ts "$wasm" "$hooks" >"$dir/node.tsv"
    RUST2_COUNT=1 deno run -A target/bench-ts/export.ts "$wasm" "$hooks" >"$dir/deno.tsv"
    RUST2_COUNT=1 bun target/bench-ts/export.ts "$wasm" "$hooks" >"$dir/bun.tsv"
    for browser in chromium firefox webkit; do
        RUST2_COUNT=1 bun target/bench-ts/browser.ts "$browser" "$wasm" "$dir/$browser" >"$dir/$browser.tsv"
    done
done
unset CARGO_TARGET_WASM32_WASIP1_RUSTFLAGS

python3 -I - "$out" >"$out/report.md" <<'PY'
import json, sys
from pathlib import Path

out = Path(sys.argv[1])
variants = ["base", "simd128"]


print("| module | variant | raw | stripped | brotli | SIMD instructions |\n|---|---|---:|---:|---:|---:|")
for level, name in [("s", 'opt-level "s"'), ("o3", "opt-level 3")]:
    for v in variants:
        d = out / v
        sizes = [(d / f"moq-{level}{ext}").stat().st_size for ext in [".wasm", ".stripped.wasm", ".stripped.wasm.br"]]
        print(f"| {name} | {v} | " + " | ".join(f"{s:,}" for s in sizes) + f" | {int((d / f'moq-{level}.simd.txt').read_text()):,} |")

def counts(v):
    metrics = json.loads((out / v / "count.json").read_text())["samples"][0]["metrics"]
    return {k.split("::ts::")[1]: next(iter(m.values()))["value"] for k, m in metrics.items()}

base, simd = counts("base"), counts("simd128")
print("\n| case | base | simd128 | change |\n|---|---:|---:|---:|")
for k in sorted(base):
    print(f"| {k} | {base[k]:,} | {simd[k]:,} | {100 * (simd[k] - base[k]) / base[k]:+.2f}% |")
PY
cat "$out/report.md"
