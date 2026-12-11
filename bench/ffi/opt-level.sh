#!/usr/bin/env bash
# One trial of rust2-ffi's dev opt-level (bench/ffi/README.md, "The export's cache"): sets the
# level, then times the queue's `ffi` test phase cold, or warm after an edit to a generator
# that changes its code and no export's output. Appends a TSV row per step to .tmp/opt-level.tsv.
# Run it through `quest gate` from the repository root: bench/ffi/opt-level.sh LEVEL cold|warm.
set -euo pipefail
level=$1 mode=$2
out=.tmp/opt-level
mkdir -p "$out"
nonce=$(date +%s%N)
log=$out/$level-$mode-$nonce

# rust2-ffi's table alone; the other packages keep main's levels.
sed -i '/^\[profile.dev.package.rust2-ffi\]$/{n;s/^opt-level = .*/opt-level = '"$level"'/}' Cargo.toml
grep -A1 '^\[profile.dev.package.rust2-ffi\]$' Cargo.toml | grep -qx "opt-level = $level"

edit=ffi/src/c.rs
needle='the export refuses a constant C cannot gate'
git checkout -- "$edit"
if [ "$mode" = cold ]; then
    mbx clean . >/dev/null
    rm -rf target ffi/target
else
    # A message no export prints, unique per trial so no store serves the edited crate.
    sed -i "s/$needle/$needle ($nonce)/" "$edit"
fi

# CPU is every waited-for descendant's user plus system time: mbx runs rustc inline.
row() {
    local step=$1
    shift
    local start end
    start=$(date +%s%N)
    /usr/bin/time -f '%U %S' -o "$log.$step.time" "$@" >"$log.$step.log" 2>&1 && status=0 || status=$?
    end=$(date +%s%N)
    # time(1) heads its line with a note when the command fails.
    read -r user sys < <(tail -n1 "$log.$step.time")
    awk -v OFS='\t' -v l="$level" -v m="$mode" -v n="$nonce" -v s="$step" -v w="$((end - start))" \
        -v u="$user" -v y="$sys" -v x="$status" -v a="$(cut -d' ' -f1 /proc/loadavg)" \
        'BEGIN { printf "%s\t%s\t%s\t%s\t%.1f\t%.1f\t%s\t%s\n", l, m, n, s, w / 1e9, u + y, x, a }' >>"$out.tsv"
}

if [ "$mode" = warm ]; then
    # The exporter's own build, as ffi/justfile's `exporter` makes it, which the phase then reuses.
    row build env PATH="${RUST2_CARGO_SHIM:+$RUST2_CARGO_SHIM:}$RUST2_TS_TOOLCHAIN/bin:$PATH" CARGO_BUILD_WARNINGS=deny \
        RUSTC_WORKSPACE_WRAPPER="$RUST2_TS_TOOLCHAIN/bin/clippy-driver" cargo build --locked --bin rust2-ffi
fi
touch "$log.start"
row phase just test --only=ffi
# Each export keeps a stamp in an exports directory beside its check's build that a reused export leaves alone:
# rewritten over total, which a warm run, whose exporter's bytes changed, must have all of.
stamps() { find -L target ffi/target -path '*/exports/*.json' "$@" 2>/dev/null | wc -l; }
echo "$(stamps -newer "$log.start")/$(stamps)" >"$log.stamps"
row export just ffi moq-write
if [ "$mode" = warm ]; then
    # The edited generators compiled, rather than a store serving an older build.
    grep -q "$needle ($nonce)" target/debug/rust2-ffi
    [ "$(cut -d/ -f1 "$log.stamps")" = "$(cut -d/ -f2 "$log.stamps")" ]
fi
# Every level's export must match byte for byte.
(cd ffi/target/export && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum | sha256sum) >"$log.export.sha"
git checkout -- "$edit"
