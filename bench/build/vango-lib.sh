# shellcheck shell=bash disable=SC2154
# Shared by vango.sh and proc-macros.sh, which source it after setting $bench, $release, and $ticks.
# measure reads $scratch, $src, and $report, and start appends to the caller's daemons array.

die() {
    echo "${0##*/}: $*" >&2
    exit 1
}

# The moq corpus entry from corpus.toml, as JSON.
moq_spec() {
    taplo get -f "$bench/corpus.toml" -o json | jq -c '.corpus[] | select(.name == "moq")'
}

# Usage: checkout_moq <spec> <dir>; clones the pinned revision, from the benchmark's cache when it has it.
checkout_moq() {
    local spec=$1 dir=$2 cache=/var/tmp/rust2-bench-$USER/src/moq rev
    rev=$(jq -r .rev <<<"$spec")
    if [[ -d $cache/.git ]] && git -C "$cache" cat-file -e "$rev^{commit}" 2>/dev/null; then
        git clone -q --shared --no-checkout "$cache" "$dir"
    else
        git clone -q --no-checkout "$(jq -r .git <<<"$spec")" "$dir"
    fi
    git -C "$dir" -c advice.detachedHead=false checkout -q "$rev"
}

# Total user plus system CPU seconds of the running daemons, which hyperfine does not count.
daemon_cpu() {
    local total=0 pid fields
    for pid in "${daemons[@]}"; do
        read -ra fields <"/proc/$pid/stat"
        # utime and stime follow the parenthesized name, which holds no spaces here.
        total=$((total + fields[13] + fields[14]))
    done
    echo "$total"
}

# Usage: start <name> <vangod serve flags>...; records the hub address in <name>.hub when serving one.
start() {
    local name=$1 line fd
    shift
    mkfifo "$scratch/$name.out"
    "$release/vangod" --socket "$scratch/run/$name.sock" serve --directory "$scratch/$name" "$@" >"$scratch/$name.out" 2>&1 &
    daemons+=($!)
    exec {fd}<"$scratch/$name.out"
    while read -r line <&"$fd"; do
        case $line in
            ready)
                # Keep draining its output so the daemon never blocks on a full pipe.
                cat <&"$fd" >"$scratch/$name.log" &
                return
                ;;
            "hub "*) echo "${line#hub }" >"$scratch/$name.hub" ;;
            *) die "vangod $name: $line" ;;
        esac
    done
    die "vangod $name exited"
}

# Usage: measure <label> <command>...; appends a row to the report.
measure() {
    local label=$1 json=$scratch/$1.json log=$scratch/$1.log before after
    shift
    before=$(daemon_cpu)
    sync
    # hyperfine reads no instruction counters under `--shell`, so bash is the benchmarked program and its
    # counters inherit to the build's processes.
    hyperfine --style none --runs 1 --export-json "$json" --output "$log" --shell none \
        "bash -c $(printf '%q' "cd $(printf '%q' "$src") && { $(printf '%q ' "$@"); } 2>&1")" ||
        { tail -40 "$log" >&2 && die "$label failed"; }
    after=$(daemon_cpu)
    jq -r --arg label "$label" --arg daemon "$(((after - before) * 100 / ticks))" '.results[0].measurements[0]
        | "| \($label) | \(if .instructions.value == null then "n/a" else .instructions.value / 1e9 | round end)"
        + " | \(.time_cpu.value * 10 | round / 10) | \($daemon | tonumber / 100) | \(.time_wall_clock.value * 10 | round / 10) |"' \
        "$json" | tee -a "$report"
}
