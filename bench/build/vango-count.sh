# shellcheck shell=bash disable=SC2154
# Shared by the shim and cold test benchmarks in a delegated systemd scope.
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
