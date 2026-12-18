#!/usr/bin/env bash
# Measure vango-shim on the vango crates of the root workspace: uncached, cold through the shim, a fresh
# worktree, and a clean rebuild in the same worktree, with a private daemon. Run from anywhere in the dev shell.
# On Linux, --pairs N instead rotates uncached/cold order with a clean daemon and target per leg, and
# reports each leg's Cargo wall time, drain time, CPU time, and retired instructions, the last two
# including the shim's detached uploads and the daemon's. Instructions hardly move with host load, so
# they show a change a busy host's wall times hide. An untimed cold build first fills the shim's
# per-user tool memos, which a cold build on a host that has used the shim finds; --empty-memos instead
# clears them every leg, measuring a toolchain's first build. --jobs J caps Cargo's parallelism.
set -euo pipefail

usage() {
    echo "usage: $0 [--pairs N [--jobs J] [--empty-memos]] (--pairs: Linux with a systemd user manager and perf)" >&2
    exit 2
}
args=("$@")
pairs=
jobs=()
memos=warm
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
        --empty-memos)
            memos=empty
            shift
            ;;
        *) usage ;;
    esac
done
if [[ -n $pairs ]] && ! [[ -r /proc/self/stat ]]; then usage; fi
# Counting a process's kernel instructions, where tracing spends most of its cost, needs a paranoia level
# of at most 1, short of which perf would count user instructions alone.
if [[ -n $pairs ]] && (($(</proc/sys/kernel/perf_event_paranoid) > 1)); then
    echo "--pairs counts kernel instructions, which needs kernel.perf_event_paranoid <= 1" >&2
    exit 2
fi
if { ((${#jobs[@]})) || [[ $memos == empty ]]; } && [[ -z $pairs ]]; then usage; fi
# Detached uploads outlive Cargo, so only a cgroup of each leg's own counts their CPU. A delegated scope
# lets this script make one per leg.
if [[ -n $pairs && -z ${VANGO_SHIM_BENCH_SCOPE:-} ]]; then
    VANGO_SHIM_BENCH_SCOPE=1 exec systemd-run --user --scope --quiet --collect -p Delegate=yes -- "$BASH" "$0" "${args[@]}"
fi
export LC_ALL=C
root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
scratch=$root/.tmp/shim-bench
packages=(-p vango -p vango-cache -p vango-exec -p vango-shim -p vangod)
cargo=$(dirname "$(readlink -f "$(command -v rustc)")")/cargo
rm -rf "$scratch"
mkdir -p "$scratch"
# shellcheck source=bench/build/vango-lib.sh
source "$root/bench/build/vango-lib.sh"
sockets=$(socket_dir)
trap 'rm -rf "$sockets"' EXIT
# vangod refuses a store below a writable checkout under umask 002.
store=$(mktemp -d "${XDG_CACHE_HOME:-$HOME/.cache}/vango-shim-bench.XXXXXX")
trap 'rm -rf "$store" "$sockets"' EXIT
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

# Usage: instructions <perf stat -x, output>, printing its retired instructions in billions. A hybrid CPU
# reports one line per core type, such as `cpu_core/instructions/`, and a type that ran nothing says
# `<not counted>`. Each counts only while the process runs on its type, so perf's default scaling by
# enabled time would count work twice; the counts are unscaled.
instructions() {
    awk -F, '$3 ~ /instructions/ && $1 ~ /^[0-9]+$/ { sum += $1; n++ } END { if (!n) exit 1; printf "%.3f\n", sum / 1e9 }' "$1" ||
        { echo "no instruction count in $1" >&2 && exit 1; }
}

start_daemon() {
    local count=()
    if [[ -n $pairs ]]; then count=(perf stat --no-scale -x "," -e instructions -o "$scratch/daemon.perf" --); fi
    coproc daemon {
        join daemon
        exec "${count[@]}" "$release/vangod" --socket "$sockets/vango.sock" serve --directory "$store/store"
    }
    trap 'stop_daemon || true; rm -rf "$store" "$sockets"' EXIT
    read -r ready <&"${daemon[0]}"
    [[ $ready == ready ]]
}

# Stop the daemon, under perf the child perf runs, since perf killed itself would report nothing.
stop_daemon() {
    # shellcheck disable=SC2154 # coproc sets daemon_PID.
    local pid=${daemon_PID:-} target=${daemon_PID:-}
    [[ -n $pid ]] || return 0
    # The file holds no newline, which read reports as end of input.
    if [[ -n $pairs ]]; then read -r target _ <"/proc/$pid/task/$pid/children" || [[ -n $target ]]; fi
    kill "$target"
    trap 'rm -rf "$store" "$sockets"' EXIT
    wait "$pid" || true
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
    local unset=() user sys drain
    while IFS= read -r name; do
        unset+=(-u "$name")
    done < <(env | grep -oE '^(CARGO|RUSTC|MBX)[^=]*' || true)
    local command=(
        env "${unset[@]}" RUSTC_WRAPPER="$3" CARGO_INCREMENTAL=1 XDG_RUNTIME_DIR="$sockets" XDG_CACHE_HOME="$scratch/xdg"
        "$cargo" build "${packages[@]}" "${jobs[@]}" --all-targets --locked -q --manifest-path "$scratch/$2/Cargo.toml"
    )
    local socket=$sockets/vango.sock
    if [[ -n $pairs ]]; then
        # Counters follow every process the leg forks, the shim's detached uploads included.
        # shellcheck disable=SC2016 # The inner shell expands its own arguments.
        perf stat --no-scale -x "," -e instructions -o "$scratch/build.perf" -- \
            "$BASH" -ec "$(declare -f leg)"'; leg "$@"' leg "$cgroup/build" "$scratch/wall" "$release/vangod" "$socket" "${command[@]}" 3>&2
    else
        leg "" "$scratch/wall" "$release/vangod" "$socket" "${command[@]}" 3>&2
    fi
    { read -r wall user sys && read -r drain; } <"$scratch/wall"
    echo "$1: wall ${wall}s user ${user}s sys ${sys}s drain ${drain}s"
    "$release/vangod" --socket "$socket" stats | grep -E '^local hits|actions,'
}

# Usage: leg <cgroup or ""> <report> <vangod> <socket> <command>...: run the build command, write Bash's
# timing report of it, then wait for the work it left behind and write how long that took. With a
# cgroup, the leg first joins it.
leg() {
    local cgroup=$1 report=$2 vangod=$3 socket=$4 start procs
    shift 4
    if [[ -n $cgroup ]]; then
        mkdir "$cgroup"
        echo "$BASHPID" >"$cgroup/cgroup.procs"
    fi
    # The shim's compiles run in processes Cargo never waits for, so user and sys leave them out.
    local TIMEFORMAT='%R %U %S'
    # Keep Cargo diagnostics on stderr while capturing only Bash's timing report.
    { time "$@" 2>&3; } 2>"$report"
    start=$EPOCHREALTIME
    # The shim uploads after Cargo returns, so the next build waits for this one's results. Perf counts a
    # process's instructions when it exits, so a counted leg also waits for every process it left running.
    if [[ -n $cgroup ]]; then
        while mapfile -t procs <"$cgroup/cgroup.procs" && ((${#procs[@]} > 1)); do sleep 0.01; done
    fi
    "$vangod" --socket "$socket" flush >/dev/null
    awk -v start="$start" -v end="$EPOCHREALTIME" 'BEGIN {printf "%.4f\n", end - start}' >>"$report"
}

# Usage: summary <file> <name>, printing the median, interquartile range, and range of its ratios.
summary() {
    sort -n "$1" | awk -v name="$2" '
        function at(q,  i) { i = 1 + q * (NR - 1); return r[int(i)] + (i - int(i)) * (r[int(i) + 1] - r[int(i)]) }
        { r[NR] = $1 } END {
            printf "%s median %.4fx iqr %.4fx..%.4fx range %.4fx..%.4fx\n", name, at(0.5), at(0.25), at(0.75), r[1], r[NR]
        }'
}

# Usage: measure <label> <wrapper>, building worktree a from a clean target and daemon, and setting
# wall_<label>, cpu_<label>, and instructions_<label>; build sets wall.
measure() {
    rm -rf "$scratch/a/target" "$sockets/vango.sock" "$store/store"
    if [[ $memos == empty ]]; then rm -rf "$scratch/xdg"; fi
    sync
    start_daemon
    build "$1" a "$2"
    stop_daemon
    local build_cpu daemon_cpu build_instructions daemon_instructions
    build_cpu=$(cpu build)
    daemon_cpu=$(cpu daemon)
    build_instructions=$(instructions "$scratch/build.perf")
    daemon_instructions=$(instructions "$scratch/daemon.perf")
    echo "CPU build ${build_cpu}s daemon ${daemon_cpu}s; instructions build ${build_instructions}G daemon ${daemon_instructions}G"
    printf -v "wall_$1" %s "$wall"
    printf -v "cpu_$1" %s "$(awk -v a="$build_cpu" -v b="$daemon_cpu" 'BEGIN {print a + b}')"
    printf -v "instructions_$1" %s "$(awk -v a="$build_instructions" -v b="$daemon_instructions" 'BEGIN {print a + b}')"
}

shim=$release/vango-shim
if [[ -n $pairs ]]; then
    if [[ $memos == warm ]]; then measure warmup "$shim"; fi
    for ((pair = 1; pair <= pairs; pair++)); do
        order=(uncached cold)
        if ((pair % 2 == 0)); then order=(cold uncached); fi
        for leg in "${order[@]}"; do
            if [[ $leg == cold ]]; then measure cold "$shim"; else measure uncached ""; fi
        done
        line="pair $pair:"
        for metric in wall cpu instructions; do
            uncached=${metric}_uncached cold=${metric}_cold
            awk -v a="${!uncached}" -v b="${!cold}" 'BEGIN {print b/a}' >>"$scratch/$metric-ratios"
            line+=" $metric $(tail -n1 "$scratch/$metric-ratios")x"
        done
        echo "$line"
    done
    for metric in wall cpu instructions; do summary "$scratch/$metric-ratios" "$metric"; done
    exit
fi
start_daemon
build uncached a ""
rm -rf "$scratch/a/target"
build "cold shim" a "$shim"
build "fresh worktree" b "$shim"
rm -rf "$scratch/b/target"
build "clean rebuild" b "$shim"
