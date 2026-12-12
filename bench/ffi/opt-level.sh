#!/usr/bin/env bash
# One Linux trial from the repository root. See bench/ffi/README.md, "The export's cache".
# Appends level, mode, trial, step, wall s, CPU s, exit status and load to .tmp/opt-level.tsv.
set -euo pipefail
if [[ $# != 2 || ! $1 =~ ^[013]$ || ! $2 =~ ^(cold|warm|export)$ ]]; then
    echo "usage: $0 3|1|0 cold|warm|export" >&2
    exit 2
fi
level=$1 mode=$2
out=.tmp/opt-level
mkdir -p "$out"
nonce=$(date +%s%N)
log=$out/$level-$mode-$nonce

# Restore the original bytes, including any local changes, even if the trial fails.
edit=ffi/src/go.rs
manifest=nightly/Cargo.toml
cp "$manifest" "$log.toml"
cp "$edit" "$log.rs"
trap 'mv "$log.toml" "$manifest"; mv "$log.rs" "$edit"' EXIT
if grep -qxF '[profile.dev.package.rust2-ffi]' "$manifest"; then
    sed -i '/^\[profile.dev.package.rust2-ffi\]$/{n;s/^opt-level = .*/opt-level = '"$level"'/;}' "$manifest"
else
    printf '\n[profile.dev.package.rust2-ffi]\nopt-level = %s\n' "$level" >>"$manifest"
fi
grep -A1 -xF '[profile.dev.package.rust2-ffi]' "$manifest" | grep -qx "opt-level = $level"

# CPU is every waited-for descendant's user plus system time. mbx runs rustc inline.
row() {
    local step=$1 start end user sys status=0
    shift
    start=$(date +%s%N)
    env time -f '%U %S' -o "$log.$step.time" "$@" >"$log.$step.log" 2>&1 || status=$?
    end=$(date +%s%N)
    read -r user sys < <(tail -n1 "$log.$step.time")
    awk -v l="$level" -v m="$mode" -v n="$nonce" -v s="$step" -v w="$((end - start))" \
        -v u="$user" -v y="$sys" -v x="$status" -v a="$(cut -d' ' -f1 /proc/loadavg)" \
        'BEGIN { printf "%s\t%s\t%s\t%s\t%.1f\t%.1f\t%s\t%s\n", l, m, n, s, w / 1e9, u + y, x, a }' >>"$out.tsv"
    if ((status)); then
        tail "$log.$step.log" >&2
        exit "$status"
    fi
}

# Same binary and environment as ffi/justfile's exporter, so the phase reuses its build.
build=(env PATH="${RUST2_CARGO_SHIM:+$RUST2_CARGO_SHIM:}$RUST2_TS_TOOLCHAIN/bin:$PATH" CARGO_BUILD_WARNINGS=deny
    RUSTC_WORKSPACE_WRAPPER="$RUST2_TS_TOOLCHAIN/bin/clippy-driver" cargo build --locked --manifest-path "$manifest" --bin rust2-ffi)
case $mode in
    cold)
        mbx clean nightly
        rm -rf nightly/target ffi/target
        row phase just test --only=ffi
        ;;
    warm)
        # A message no export prints, unique per trial so no store serves the edited crate.
        needle='names no system libraries: stage it again with this rust2-ffi'
        grep -qF "$needle" "$edit"
        sed -i "s/$needle/$needle ($nonce)/" "$edit"
        row build "${build[@]}"
        grep -qF "$needle ($nonce)" nightly/target/debug/rust2-ffi
        touch "$log.start"
        row phase just test --only=ffi
        # Reusing a fixture's bindings leaves its stamp untouched.
        stamps() { find -L nightly/target/tmp -path '*/exports/*.json' "$@" | wc -l; }
        fresh=$(stamps -newer "$log.start")
        total=$(stamps)
        echo "$fresh/$total" >"$log.stamps"
        ((fresh > 0 && fresh == total))
        ;;
    export)
        row build "${build[@]}"
        # Missing a generated file forces generation even after the phase wrote the same export.
        rm -f ffi/target/export/moq/exports.txt
        row export just ffi moq-write
        ;;
esac
test -s ffi/target/export/moq/exports.txt
(cd ffi/target/export && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum | sha256sum) >"$log.export.sha"
