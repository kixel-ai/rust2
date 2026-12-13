#!/usr/bin/env bash
# Measure vango-shim on the vango crates of the root workspace: uncached, cold through the shim, a fresh
# worktree, and a clean rebuild in the same worktree, with a private daemon. Run from anywhere in the dev shell.
# On Linux, --pairs N instead rotates uncached/cold order with a clean daemon and target per leg, and
# reports each leg's wall and CPU time, the CPU including the shim's detached uploads and the daemon's.
# --jobs J caps Cargo's parallelism, so a busy host's load moves the wall ratio less.
set -euo pipefail

usage() {
    echo "usage: $0 [--pairs N [--jobs J]] (--pairs: Linux with a systemd user manager)" >&2
    exit 2
}
args=("$@")
pairs=
jobs=()
while (($#)); do
    case $1 in
        --pairs)
            [[ ${2:-} =~ ^[1-9][0-9]*$ ]] || usage
            pairs=$2
            shift 2
            ;;
        --jobs)
            [[ ${2:-} =~ ^[1-9][0-9]*$ ]] || usage
            jobs=(-j "$2")
            shift 2
            ;;
        *) usage ;;
    esac
done
if [[ -n $pairs ]] && ! [[ -r /proc/self/stat ]]; then usage; fi
if ((${#jobs[@]})) && [[ -z $pairs ]]; then usage; fi
# Detached uploads outlive Cargo, so only a cgroup of each leg's own counts their CPU. A delegated scope
# lets this script make one per leg.
if [[ -n $pairs && -z ${VANGO_SHIM_BENCH_SCOPE:-} ]]; then
    VANGO_SHIM_BENCH_SCOPE=1 exec systemd-run --user --scope --quiet --collect -p Delegate=yes -- "$BASH" "$0" "${args[@]}"
fi
export LC_ALL=C
root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
scratch=$root/.tmp/shim-bench
packages=(-p vango -p vango-cache -p vango-shim -p vangod)
cargo=$(dirname "$(readlink -f "$(command -v rustc)")")/cargo
rm -rf "$scratch"
mkdir -p "$scratch"
# vangod refuses a socket directory others can write, whatever the umask, and a store below one, as a
# checkout is under umask 002.
mkdir -m 700 "$scratch/run"
store=$(mktemp -d "${XDG_CACHE_HOME:-$HOME/.cache}/vango-shim-bench.XXXXXX")
trap 'rm -rf "$store"' EXIT
cargo build --manifest-path "$root/Cargo.toml" --release --locked -q -p vango-shim -p vangod
release=$(cargo metadata --manifest-path "$root/Cargo.toml" --format-version 1 --no-deps |
    grep -oE '"target_directory":"[^"]*"' | cut -d'"' -f4)/release
if [[ -n $pairs ]]; then
    cgroup=/sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)
fi

# Usage: join <cgroup>, moving this subshell into a new child cgroup of this scope, if any.
join() {
    if [[ -n $pairs ]]; then
        mkdir "$cgroup/$1"
        echo "$BASHPID" >"$cgroup/$1/cgroup.procs"
    fi
}

# Usage: cpu <cgroup>, printing its CPU seconds once its processes have all exited, and removing it.
cpu() {
    local dir=$cgroup/$1 key value tries
    for ((tries = 0; tries < 1000; tries++)); do
        grep -qx 'populated 0' "$dir/cgroup.events" && break
        sleep 0.01
    done
    while read -r key value; do
        [[ $key == usage_usec ]] && awk -v usec="$value" 'BEGIN {printf "%.3f\n", usec / 1e6}'
    done <"$dir/cpu.stat"
    rmdir "$dir"
}

start_daemon() {
    coproc daemon {
        join daemon
        exec "$release/vangod" --socket "$scratch/run/vango.sock" serve --directory "$store/store"
    }
    # shellcheck disable=SC2154 # coproc sets daemon_PID.
    trap 'kill "$daemon_PID"; rm -rf "$store"' EXIT
    read -r ready <&"${daemon[0]}"
    [[ $ready == ready ]]
}

while IFS= read -r -d '' file; do
    for wt in a b; do
        mkdir -p "$scratch/$wt/$(dirname "$file")"
        cp -P "$root/$file" "$scratch/$wt/$file"
    done
done < <(git -C "$root" ls-files -z)

# Usage: build <label> <worktree> <wrapper>
build() {
    # Cargo's own environment, as an outer cargo or cache shim set it, would change what it builds.
    # Incremental compilation, Cargo's default for these builds, is on even where a user's config turns it
    # off, since the shim seeds workspace crates' sessions.
    local unset=()
    while IFS= read -r name; do
        unset+=(-u "$name")
    done < <(env | grep -oE '^(CARGO|RUSTC|MBX)[^=]*' || true)
    # The shim's compiles run in processes Cargo never waits for, so user and sys leave them out under it.
    local TIMEFORMAT='%R %U %S'
    # Keep Cargo diagnostics on stderr while capturing only Bash's timing report, which a subshell that
    # execs its last command would not print.
    { time (
        join build
        env "${unset[@]}" RUSTC_WRAPPER="$3" CARGO_INCREMENTAL=1 XDG_RUNTIME_DIR="$scratch/run" XDG_CACHE_HOME="$scratch/xdg" \
            "$cargo" build "${packages[@]}" "${jobs[@]}" --all-targets --locked -q --manifest-path "$scratch/$2/Cargo.toml" 2>&3
    ); } 3>&2 2>"$scratch/wall"
    read -r wall user sys <"$scratch/wall"
    echo "$1: wall ${wall}s user ${user}s sys ${sys}s"
    # The shim uploads after Cargo returns, so the next build waits for this one's results.
    time_start=$EPOCHREALTIME
    "$release/vangod" --socket "$scratch/run/vango.sock" flush >/dev/null
    awk -v start="$time_start" -v end="$EPOCHREALTIME" 'BEGIN {printf "flush %.4fs\n", end-start}'
    "$release/vangod" --socket "$scratch/run/vango.sock" stats | grep -E '^local hits|actions,'
}

# Usage: summary <file> <name>, printing the median, interquartile range, and range of its ratios.
summary() {
    sort -n "$1" | awk -v name="$2" '
        function at(q,  i) { i = 1 + q * (NR - 1); return r[int(i)] + (i - int(i)) * (r[int(i) + 1] - r[int(i)]) }
        { r[NR] = $1 } END {
            printf "%s median %.4fx iqr %.4fx..%.4fx range %.4fx..%.4fx\n", name, at(0.5), at(0.25), at(0.75), r[1], r[NR]
        }'
}

shim=$release/vango-shim
if [[ -n $pairs ]]; then
    for ((pair = 1; pair <= pairs; pair++)); do
        order=(uncached cold)
        if ((pair % 2 == 0)); then order=(cold uncached); fi
        for leg in "${order[@]}"; do
            rm -rf "$scratch"/{a/target,xdg,run/vango.sock} "$store/store"
            sync
            start_daemon
            if [[ $leg == cold ]]; then
                build cold a "$shim"
            else
                build uncached a ""
            fi
            pid=$daemon_PID
            kill "$pid"
            trap 'rm -rf "$store"' EXIT
            wait "$pid" || [[ $? == 143 ]]
            build_cpu=$(cpu build)
            daemon_cpu=$(cpu daemon)
            echo "CPU build ${build_cpu}s daemon ${daemon_cpu}s"
            printf -v "${leg}_wall" %s "$wall"
            printf -v "${leg}_cpu" %s "$(awk -v a="$build_cpu" -v b="$daemon_cpu" 'BEGIN {print a + b}')"
        done
        # shellcheck disable=SC2154 # printf -v sets each leg's times.
        awk -v a="$uncached_wall" -v b="$cold_wall" 'BEGIN {print b/a}' >>"$scratch/wall-ratios"
        # shellcheck disable=SC2154
        awk -v a="$uncached_cpu" -v b="$cold_cpu" 'BEGIN {print b/a}' >>"$scratch/cpu-ratios"
        echo "pair $pair: wall $(tail -n1 "$scratch/wall-ratios")x CPU $(tail -n1 "$scratch/cpu-ratios")x"
    done
    summary "$scratch/wall-ratios" "wall"
    summary "$scratch/cpu-ratios" "CPU"
    exit
fi
start_daemon
build uncached a ""
rm -rf "$scratch/a/target"
build "cold shim" a "$shim"
build "fresh worktree" b "$shim"
rm -rf "$scratch/b/target"
build "clean rebuild" b "$shim"
