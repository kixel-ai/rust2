#!/usr/bin/env bash
# Compare the first and later moq-net edits after restoring a worktree, using the same nextest
# packages as the mbx measurement in README.md. Run in the build-bench shell after building
# vangod and the selected client in release mode. Pass the release directory, then vango or vango-shim.
set -euo pipefail
export LC_ALL=C
bench=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$bench/../.." && pwd)
release=$(realpath "${1:?pass the release directory holding the client and vangod}")
# shellcheck source=bench/build/vango-lib.sh
source "$bench/vango-lib.sh"

mkdir -p "$root/.tmp"
scratch=$(mktemp -d "$root/.tmp/vango-seed.XXXXXXXX")
echo "Results in $scratch"
report=$scratch/report.md
ticks=$(getconf CLK_TCK)
daemons=()
cleanup() {
    local pid
    for pid in "${daemons[@]}"; do
        kill "$pid"
        wait "$pid" || true
    done
}
trap cleanup EXIT
mkdir -m 700 "$scratch/run"
start vango
spec=$(moq_spec)
checkout_moq "$spec" "$scratch/a"
cp -a "$scratch/a" "$scratch/b"
mapfile -t packages < <(jq -r '.test[] | select(startswith("--package="))' <<<"$spec")
hub=$(jq -r .hub <<<"$spec")
while IFS= read -r name; do
    unset "$name"
done < <(env | grep -oE '^(CARGO|RUSTC|RUSTDOC|RUSTFLAGS|MBX)[^=]*' || true)
export PATH="${RUST2_BENCH_NIGHTLY:?enter the build-bench shell}:$PATH"
export CARGO_INCREMENTAL=1 XDG_RUNTIME_DIR=$scratch/run XDG_CACHE_HOME=$scratch/xdg
case ${2:-vango-shim} in
    vango)
        build=("$release/vango" test --no-run "${packages[@]}")
        profile=target/vango/debug
        cpu="vango CPU-s"
        ;;
    vango-shim)
        export RUSTC_WRAPPER=$release/vango-shim
        build=(cargo nextest run --no-run --locked "${packages[@]}")
        profile=target/debug
        cpu="Cargo CPU-s (excludes detached compilers)"
        ;;
    *) die "expected vango or vango-shim" ;;
esac
{
    rustc -V
    echo
    echo "| run | instructions (G) | $cpu | daemon CPU-s | wall s |"
    echo "| --- | ---: | ---: | ---: | ---: |"
} >"$report"
for step in cold restored first-edit later-edit; do
    case $step in
        cold) src=$scratch/a ;;
        restored) src=$scratch/b ;;
        first-edit)
            # A dependency embedding OUT_DIR can force a local rebuild during restore. Set aside
            # those sessions so every edited unit has to use the daemon for its seed.
            if [[ -d $src/$profile/incremental ]]; then
                mv "$src/$profile/incremental" "$scratch/restored-sessions"
            fi
            "$bench/run.sh" edit "$src/$hub"
            ;;
        later-edit) "$bench/run.sh" edit "$src/$hub" ;;
    esac
    # Hybrid CPUs expose separate PMUs. Scaling each to the full run double counts
    # time spent on the other core type. Count only the build process tree.
    before=$(daemon_cpu)
    sync
    TIMEFORMAT='%R %U %S'
    log=$scratch/$step.log
    counts=$scratch/$step.perf
    (cd "$src" && { time perf stat --no-scale -x, -e instructions:u -o "$counts" -- "${build[@]}" >"$log" 2>&1; }) 2>"$scratch/time" ||
        { tail -40 "$log" >&2 && die "$step failed"; }
    after=$(daemon_cpu)
    read -r wall user sys <"$scratch/time"
    awk -F, -v step="$step" -v wall="$wall" -v user="$user" -v sys="$sys" \
        -v daemon="$((after - before))" -v ticks="$ticks" '
        $3 ~ /instructions/ && $1 ~ /^[0-9]+$/ { total += $1 }
        END {
            if (!total) exit 1
            printf "| %s | %.0f | %.2f | %.2f | %.2f |\n", step, total/1e9, user+sys, daemon/ticks, wall
        }' "$counts" | tee -a "$report"
    "$release/vangod" flush
    "$release/vangod" stats
    [[ $step != restored ]] || continue
    if [[ $profile == target/vango/debug ]]; then
        jq -e 'any(.[]; .mounted)' "$src/$profile/vango-tests.json" >/dev/null || die "no mounted tests"
    fi
    sessions=("$src/$profile"/incremental/vango-*/*/s-*/dep-graph.bin)
    [[ -f ${sessions[0]} ]] || die "no mounted incremental sessions"
done
