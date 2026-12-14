#!/usr/bin/env bash
# Cargo's RUSTC_WRAPPER for proc-macros.sh: runs one compile under `perf stat` and writes its crate, package,
# crate types, extern files, and retired user-space instructions as one JSON file in $PROC_MACRO_UNITS.
# Probes, which name no crate or `___`, run unmeasured. Usage: perf-rustc.sh RUSTC ARGS...
set -euo pipefail

rustc=$1
shift
crate='' extra='' types=() externs=()
previous=''
for arg in "$@"; do
    case $previous in
        --crate-name) crate=$arg ;;
        --crate-type) types+=("$arg") ;;
        --extern) [[ $arg == *=* ]] && externs+=("${arg#*=}") ;;
        -C) [[ $arg == extra-filename=* ]] && extra=${arg#extra-filename=} ;;
    esac
    previous=$arg
done
[[ -n $crate && $crate != ___ ]] || exec "$rustc" "$@"

out=$(mktemp "$PROC_MACRO_UNITS/unit-XXXXXX")
status=0
perf stat --no-scale -x, -e instructions:u -o "$out.perf" -- "$rustc" "$@" || status=$?
# A hybrid CPU reports one line per core type, such as `cpu_core/instructions:u/`, each counting only while the
# compile ran on that type; `--no-scale` keeps perf from extrapolating each to the whole run.
instructions=$(awk -F, '$3 ~ /instructions/ { sum += $1 } END { print sum + 0 }' "$out.perf")
jq -n --arg crate "$crate" --arg extra "$extra" --arg package "${CARGO_PKG_NAME:-}" \
    --arg version "${CARGO_PKG_VERSION:-}" --arg instructions "$instructions" \
    --args '{crate: $crate, extra: $extra, package: $package, version: $version,
        instructions: ($instructions | tonumber), types: ($ARGS.positional | map(select(startswith("type:")) | ltrimstr("type:"))),
        externs: ($ARGS.positional | map(select(startswith("extern:")) | ltrimstr("extern:")))}' \
    "${types[@]/#/type:}" "${externs[@]/#/extern:}" >"$out.json"
rm -f "$out" "$out.perf"
exit "$status"
