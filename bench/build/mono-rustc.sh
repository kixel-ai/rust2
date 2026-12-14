#!/usr/bin/env bash
# Cargo's RUSTC_WRAPPER for mono-bank.sh: runs one compile under `perf stat`, writing to $MONO_UNITS/<unit>/
# `unit.json` with the crate, package, crate types, whether it is a test harness, and its retired user-space
# instructions. With MONO_LIST=1 it also turns on rustc's mono-item listing (`items`, the MONO_ITEM lines),
# which costs instructions of its own. Probes, which name no crate or `___`, run unmeasured.
# Usage: mono-rustc.sh RUSTC ARGS...
set -euo pipefail

rustc=$1
shift
crate='' extra='' test=false types=()
previous=''
for arg in "$@"; do
    case $previous in
        --crate-name) crate=$arg ;;
        --crate-type) types+=("$arg") ;;
        -C) [[ $arg == extra-filename=* ]] && extra=${arg#extra-filename=} ;;
    esac
    [[ $arg == --test ]] && test=true
    previous=$arg
done
[[ -n $crate && $crate != ___ ]] || exec "$rustc" "$@"

dir=$(mktemp -d "$MONO_UNITS/$crate$extra-XXXXXX")
status=0
list=()
[[ ${MONO_LIST:-} == 1 ]] && list=(-Zprint-mono-items=yes)
perf stat --no-scale -x, -e instructions:u -o "$dir/perf" -- "$rustc" "$@" "${list[@]}" >"$dir/items" || status=$?
# A hybrid CPU reports one line per core type, such as `cpu_core/instructions:u/`, each counting only while the
# compile ran on that type; `--no-scale` keeps perf from extrapolating each to the whole run.
instructions=$(awk -F, '$3 ~ /instructions/ { sum += $1 } END { print sum + 0 }' "$dir/perf")
jq -n --arg crate "$crate" --arg extra "$extra" --arg package "${CARGO_PKG_NAME:-}" --argjson test "$test" \
    --arg instructions "$instructions" --args \
    '{crate: $crate, extra: $extra, package: $package, test: $test, instructions: ($instructions | tonumber),
        types: $ARGS.positional}' "${types[@]}" >"$dir/unit.json"
rm -f "$dir/perf"
exit "$status"
