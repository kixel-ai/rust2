#!/usr/bin/env bash
# Measure moq's web module built with and without `-Ctarget-feature=+simd128`: its size at the
# bench's `opt-level = 3` and the release builder's "s", raw, without custom sections, and
# brotli'd; its SIMD instructions; ts-node's instruction count per case; and the shipped "s"
# module's wall times on Node, Deno, Bun, Chromium, Firefox, and WebKit, which fail on a module
# an engine refuses: its cold start and the codec caller (moq/bench/caller/cold.ts) and each of
# export.ts's cases, `rounds` paired rounds each. Writes <out>/report.md (bench/ffi/simd128.md's tables).
#
# From the repository root, in the bench shell, x86_64 Linux:
#   quest gate nix develop .#bench --command bench/ffi/simd128.sh [out-dir] [rounds]
set -euo pipefail
out=$(mkdir -p "${1:-.tmp/simd128}" && cd "${1:-.tmp/simd128}" && pwd)
rounds=${2:-7}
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
    RUST2_COUNT_LANGS=ts-node just ffi count run --out "$dir/count.json" >"$dir/count.log"
    grep -q '("TARGET_FEATURE", "[^"]*simd128' target/export/moq-web/build.rs || [ "$variant" = base ] || {
        echo "simd128.sh: the export's proof does not record simd128" >&2
        exit 1
    }
    cp target/export/moq-web/target/wasm32-wasip1/release/moq.wasm "$dir/moq-o3.wasm"
    PATH="${RUST2_CARGO_SHIM:+$RUST2_CARGO_SHIM:}${RUST2_TOOLCHAIN:?}/bin:$PATH" CARGO_PROFILE_RELEASE_OPT_LEVEL=s cargo build --locked --quiet --release --manifest-path target/export/moq-web/Cargo.toml \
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
    # The TypeScript programs over this variant's binding, whose load checks it is this build.
    cp -r target/bench-ts "$dir/bench-ts"
done
unset CARGO_TARGET_WASM32_WASIP1_RUSTFLAGS

# `script` from `variant`'s programs on `engine`, over its shipped "s" module, in a new process.
run() {
    local engine=$1 variant=$2 script=$3
    local bench=$out/$variant/bench-ts wasm=$out/$variant/moq-s.wasm
    case "$engine" in
        node) node "$bench/$script" "$wasm" ;;
        deno) deno run -A "$bench/$script" "$wasm" ;;
        bun) bun "$bench/$script" "$wasm" ;;
        *) bun "$bench/browser.ts" "$engine" "$wasm" "$out/wall/$engine/browser" "$script" ;;
    esac
}

# A shared host's load drifts over minutes, so each round runs both variants back to back,
# alternating which goes first, and the report judges each round's ratio rather than either
# variant's own medians. Each round's 1-minute load average goes beside it.
rm -rf "$out/wall"
for engine in node deno bun chromium firefox webkit; do
    mkdir -p "$out/wall/$engine"
    for ((r = 0; r < rounds; r++)); do
        order=(base simd128)
        if ((r % 2)); then order=(simd128 base); fi
        cut -d' ' -f1 /proc/loadavg >>"$out/wall/$engine/load.txt"
        for script in cold export; do
            for variant in "${order[@]}"; do
                run "$engine" "$variant" "$script.ts" >"$out/wall/$engine/$variant.$r.$script.tsv"
            done
        done
    done
done

python3 -I - "$out" "$rounds" >"$out/report.md" <<'PY'
import json, math, statistics, sys
from pathlib import Path

out = Path(sys.argv[1])
rounds = int(sys.argv[2])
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

# Each engine's wall times: each variant's median over the rounds, the median of the rounds'
# simd128/base ratios, their range, and which variant every round agrees is faster, if any.
COLD = ["compile", "instantiate", "codec first", "codec warm"]

def sig(v):
    """`v` to three significant figures, without an exponent."""
    return f"{v:,.{max(0, 2 - math.floor(math.log10(abs(v))))}f}" if v else "0"

def tsv(path):
    return {line.split("\t")[0]: float(line.split("\t")[1]) for line in path.read_text().splitlines() if line}

for engine in ["node", "deno", "bun", "chromium", "firefox", "webkit"]:
    d = out / "wall" / engine
    runs = {v: [tsv(d / f"{v}.{r}.cold.tsv") | tsv(d / f"{v}.{r}.export.tsv") for r in range(rounds)] for v in variants}
    load = [float(x) for x in (d / "load.txt").read_text().split()]
    print(f"\n#### {engine}\n\n{rounds} rounds, load average {min(load):.0f}–{max(load):.0f}.\n")
    print("| case | base | simd128 | change | rounds' range | every round |\n|---|---:|---:|---:|---:|---|")
    for k in runs["base"][0]:
        # export.ts's cases are per call, in ns, but its throughputs, in MB/s, which rise as
        # they speed up; the cold start's are once, in ms.
        rate = k.startswith("mbps:")
        unit, scale = ("ms", 1e6) if k in COLD else ("MB/s", 1) if rate else ("ns", 1)
        b, s = ([r[k] / scale for r in runs[v]] for v in variants)
        ratios = [y / x - 1 for x, y in zip(b, s)]
        up, down = ("faster", "slower") if rate else ("slower", "faster")
        agree = up if min(ratios) > 0 else down if max(ratios) < 0 else ""
        print(f"| {k} | {sig(statistics.median(b))} {unit} | {sig(statistics.median(s))} {unit} | {100 * statistics.median(ratios):+.1f}% "
              f"| {100 * min(ratios):+.0f}% to {100 * max(ratios):+.0f}% | {agree} |")
PY
cat "$out/report.md"
