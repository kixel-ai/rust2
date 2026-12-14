#!/usr/bin/env bash
# Run from ffi/ by xtask with the pinned nightly on PATH.
set -euo pipefail
out=target/export/moq
hooks=$PWD/target/hooks/libhooks.so
wasm=target/export/moq-web/target/wasm32-wasip1/release/moq.wasm
lang=$1
case "$lang" in
    rust) exec target/bench-rust/target/release/bench ;;
    c) exec target/bench-export ;;
    cpp) exec target/bench-export-cpp ;;
    moq-c) exec target/bench-moq-c ;;
    kotlin) exec kotlin -Djava.library.path="$out/target/kotlin/release:$PWD/target/hooks" -cp "target/bench-kt:$KOTLINX_COROUTINES" ExportKt ;;
    python) PYTHONPATH="$out/python" exec python3 -P moq/bench/export.py "$hooks" ;;
    swift) exec target/bench-export-swift ;;
    go) exec target/bench-go/bench ;;
    ts-node)
        # Counted, V8 compiles, tiers the module up, and collects on this thread alone, as
        # its allocations schedule rather than time, and export.ts collects before each
        # case and gives the module a clock that moves only as it is read.
        flags=()
        [ -z "${RUST2_COUNT:-}" ] || flags=(--expose-gc --predictable --predictable-gc-schedule --single-threaded --wasm-sync-tier-up)
        exec node ${flags[@]+"${flags[@]}"} target/bench-ts/export.ts "$wasm" "$PWD/target/hooks/hooks.node"
        ;;
    ts-addon) exec node target/bench-node/main.ts ;;
    ts-chromium | ts-firefox) exec bun target/bench-ts/browser.ts "${lang#ts-}" "$wasm" "target/bench-browser/${lang#ts-}" ;;
    *)
        echo "bench-program: no language $lang" >&2
        exit 1
        ;;
esac
