# shellcheck shell=bash disable=SC2154
# Shared by the vango benchmarks. Callers set $bench, $release, and $ticks.
# measure reads $scratch, $src, and $report, and init_daemons owns the sockets and daemons.

die() {
    echo "${0##*/}: $*" >&2
    exit 1
}

# The moq corpus entry from corpus.toml, as JSON.
moq_spec() {
    taplo get -f "$bench/corpus.toml" -o json | jq -c --arg rev "$(taplo get -f "$bench/../../moq.toml" build_rev)" '.corpus[] | select(.name == "moq") | .rev = $rev'
}

# Usage: checkout_moq <spec> <dir>; clones the pinned revision, from the benchmark's cache when it has it.
checkout_moq() {
    local spec=$1 dir=$2 cache=$bench/../../.work/moq/repo.git rev origin
    rev=$(jq -r .rev <<<"$spec")
    if [[ -d $cache ]] && git -C "$cache" cat-file -e "$rev^{commit}" 2>/dev/null; then
        origin=$cache
    else
        origin=$(jq -r .git <<<"$spec")
    fi
    git init -q "$dir"
    git -C "$dir" fetch -q --no-tags --depth=1 "$origin" "$rev"
    git -C "$dir" checkout -q --detach "$rev"
}

# rind's pin, public, so the run is reproducible anywhere.
rind_git=https://github.com/kixel-ai/rind
rind_rev=70c732674681f68eb471b2dba2bc1cfdc0e6a706

# Usage: copy_tree <repo> <dir>; the repository's tracked files, as they are in its worktree.
copy_tree() {
    local file
    while IFS= read -r -d '' file; do
        # A submodule is a directory here; its corpus checks it out itself.
        [[ -L $1/$file || -f $1/$file ]] || continue
        mkdir -p "$2/$(dirname "$file")"
        cp -P "$1/$file" "$2/$file"
    done < <(git -C "$1" ls-files -z)
}

require_moq_pro() {
    [[ -n ${MOQ_PRO_DIR:-} && -f $MOQ_PRO_DIR/rs/api/Cargo.toml && -e $MOQ_PRO_DIR/.git ]] ||
        die "moq-pro needs MOQ_PRO_DIR set to a moq.pro checkout"
    moq_pro_rev=$(git -C "$MOQ_PRO_DIR" ls-tree HEAD moq | awk '$2 == "commit" {print $3}')
    [[ -n $moq_pro_rev ]] || die "moq.pro has no moq submodule"
}

# Both benchmarks use the same sources and packages. The edit is relative to the workspace root.
# shellcheck disable=SC2034 # packages, hub and extra are outputs for the caller.
consumer_corpus() {
    case $1 in
        tokio | quinn)
            # A group-writable checkout ancestor makes vangod refuse a store in scratch.
            store_root=$(mktemp -d "$sockets/$1.XXXXXXXX")
            local spec
            spec=$(taplo get -f "$bench/consumers.toml" -o json "$1")
            git init -q "$src"
            git -C "$src" fetch -q --no-tags --depth=1 "$(jq -r .git <<<"$spec")" "$(jq -r .rev <<<"$spec")"
            git -C "$src" checkout -q --detach FETCH_HEAD
            if [[ $1 == tokio ]]; then
                (cd "$src" && RUSTC_BOOTSTRAP=1 cargo generate-lockfile -q -Zunstable-options \
                    --publish-time "$(jq -r .publish_time <<<"$spec")")
                hub=tokio/src/runtime/handle.rs
                body='pub fn current() -> Self {'
                # Its timers use real clocks, and one test reads /proc/self/task, which the sandbox hides.
                extra=(--no-sandbox --real-time)
            else
                hub=quinn/src/endpoint.rs
                body='pub fn local_addr(&self) -> io::Result<SocketAddr> {'
                extra=(--real-time)
            fi
            echo "$(jq -r .lock_sha256 <<<"$spec")  $src/Cargo.lock" | sha256sum -c -
            mapfile -t packages < <(jq -r '.cargo[]' <<<"$spec")
            ;;
        rind)
            git clone -q --no-checkout "$rind_git" "$src"
            git -C "$src" -c advice.detachedHead=false checkout -q "$rind_rev"
            packages=(--package=rind --package=rind-digest --package=rind-aead --package=rind-kem
                --package=rind-signature --package=rind-rustls)
            hub=rind/src/lib.rs
            ;;
        moq-pro)
            copy_tree "$MOQ_PRO_DIR" "$src"
            # The moq submodule, from its own checkout when that has the pinned commit.
            if [[ -d $MOQ_PRO_DIR/moq/.git || -f $MOQ_PRO_DIR/moq/.git ]] &&
                git -C "$MOQ_PRO_DIR/moq" cat-file -e "$moq_pro_rev^{commit}" 2>/dev/null; then
                git clone -q --shared --no-checkout "$MOQ_PRO_DIR/moq" "$src/moq"
            else
                git clone -q --no-checkout https://github.com/moq-dev/moq "$src/moq"
            fi
            git -C "$src/moq" -c advice.detachedHead=false checkout -q "$moq_pro_rev"
            packages=(--package=api)
            hub=rs/api/src/lib.rs
            ;;
    esac
}

# Keep even vangod's temporary bind path short, regardless of the checkout and TMPDIR.
socket_dir() {
    mktemp -d /tmp/vango-bench.XXXXXXXX
}

init_daemons() {
    daemons=()
    sockets=$(socket_dir)
    trap cleanup_daemons EXIT
}

stop_daemons() {
    local pid
    for pid in "${daemons[@]}"; do
        kill "$pid" 2>/dev/null || true
        wait "$pid" 2>/dev/null || true
    done
    daemons=()
}

cleanup_daemons() {
    stop_daemons
    rm -rf "$sockets"
}

start_peers() {
    # The hub grants write access to its token, so another local user who could guess or read it could
    # publish artifacts the parity step then runs.
    local token
    token=$(od -An -tx1 -N32 /dev/urandom | tr -d ' \n')
    (
        umask 077
        printf '%s' "$token" >"$scratch/token"
        printf '{"%s": {"read": ["local"], "write": ["local"]}}' "$(printf '%s' "$token" | b3sum --no-names)" \
            >"$scratch/tokens.json"
    )
    start a --hub 127.0.0.1:0 --hub-tokens "$scratch/tokens.json"
    start b --remote "http://$(cat "$scratch/a.hub")" --remote-token "$scratch/token"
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
    "$release/vangod" --socket "$sockets/$name.sock" serve --directory "${store_root:-$scratch}/$name" "$@" >"$scratch/$name.out" 2>&1 &
    daemons+=($!)
    exec {fd}<"$scratch/$name.out"
    while read -r line <&"$fd"; do
        case $line in
            ready)
                # Keep draining its output so the daemon never blocks on a full pipe.
                cat <&"$fd" >"$scratch/$name.log" &
                exec {fd}<&-
                return
                ;;
            "hub "*) echo "${line#hub }" >"$scratch/$name.hub" ;;
            *) die "vangod $name: $line" ;;
        esac
    done
    die "vangod $name exited"
}

# Usage: counted <label>; the retired instructions measure counted for that run, summed over core types.
counted() {
    awk -F, '$3 ~ /instructions/ { sum += $1 } END { print sum + 0 }' "$scratch/$1.perf"
}

# Time one command and retain its raw counters for either report format.
measure_raw() {
    local label=$1 events=$2 json=$scratch/$1.json log=$scratch/$1.log
    shift 2
    sync
    # perf stat counts the build's processes, which inherit its counters. hyperfine's own count reads one PMU,
    # so on a hybrid CPU it misses every instruction an efficiency core ran, where perf stat lists each core
    # type's; `--no-scale` keeps it from extrapolating each type's count to the whole run.
    hyperfine --style none --runs 1 --export-json "$json" --output "$log" --shell none \
        "perf stat --no-scale -x, -e $events -o $(printf '%q' "$scratch/$label.perf") -- bash -c $(printf '%q' "cd $(printf '%q' "$src") && { $(printf '%q ' "$@"); } 2>&1")" ||
        { tail -40 "$log" >&2 && die "$label failed"; }
}

# Usage: measure <label> <command>...; appends a row to the report.
measure() {
    local label=$1 json=$scratch/$1.json before after instructions
    shift
    local events=${perf_events:-instructions:u} cpu=null
    before=$(daemon_cpu)
    measure_raw "$label" "$events" "$@"
    after=$(daemon_cpu)
    instructions=$(counted "$label")
    if [[ $events == *,task-clock ]]; then
        ((instructions)) || die "no instruction counters for $label"
        cpu=$(awk -F, '$2 == "msec" && $3 == "task-clock" && $1 > 0 {print $1 / 1000}' "$scratch/$label.perf")
    fi
    jq -r --argjson cpu "$cpu" --arg label "$label" --arg daemon "$(((after - before) * 100 / ticks))" --argjson instructions "$instructions" \
        '.results[0].measurements[0]
        | "| \($label) | \(if $instructions == 0 then "n/a" else $instructions / 1e9 | round end)"
        + " | \(($cpu // .time_cpu.value) * 10 | round / 10) | \($daemon | tonumber / 100) | \(.time_wall_clock.value * 10 | round / 10) |"' \
        "$json" | tee -a "$report"
}
