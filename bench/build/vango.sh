#!/usr/bin/env bash
# Measures vango against cargo on a test build, in retired instructions: cargo, then vango cold, a no-op
# rebuild, a wiped target restored from its own daemon, the same restored by a peer daemon from the first
# one's hub, and clippy-driver lint runs warning and then denying warnings. Then checks that `vango test`
# passes and fails exactly the tests `cargo test` does, exiting non-zero when it does not. `links` instead
# measures moq's test-build, test-run, and test-edit with unified test binaries against per-target links.
# tokio and quinn compare cargo, cargo with vango-shim, and vango, including cross-root vango reuse.
# Usage: vango.sh [moq|rust2|rind|tokio|quinn|moq-pro|links]... (default: moq rust2)
#        vango.sh --cold-pairs N [--count] [moq|rust2]... (alternate order at Cargo's dev opt-level)
#
# moq is moq.toml's build_rev with corpus.toml's test packages. rust2 is this checkout's vango crates. Results land in
# .tmp/vango-bench/<name>/report.md or .tmp/vango-bench/cold-pairs/<name>/report.md.
# It enters the build-experiments shell itself.
set -euo pipefail

bench=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$bench/../.." && pwd)
if [[ -z ${RUST2_BENCH_EXPERIMENTS:-} ]]; then
    exec nix develop "$root#build-experiments" --command "$bench/vango.sh" "$@"
fi

# shellcheck source=bench/build/vango-lib.sh
source "$bench/vango-lib.sh"

counters=false
pairs=0
if [[ ${1:-} == --cold-pairs ]]; then
    [[ ${2:-} =~ ^[1-9][0-9]*$ ]] || die "--cold-pairs needs a positive integer"
    pairs=$2
    pair_flags=${RUSTFLAGS:-}
    shift 2
    if [[ ${1:-} == --count ]]; then
        shift
        counters=true
        (($(</proc/sys/kernel/perf_event_paranoid) <= 1)) || die "counting kernel instructions needs perf_event_paranoid <= 1"
        export LC_ALL=C
        cgroup=/sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)
        [[ -w $cgroup ]] || die "--count needs a delegated scope (see vango-tail.sh)"
        # shellcheck source=bench/build/vango-count.sh
        source "$bench/vango-count.sh"
    fi
fi

# Cargo's own environment, as an outer cargo or cache shim set it, would change what either tool builds.
while IFS= read -r name; do
    unset "$name"
done < <(env | grep -oE '^(CARGO|RUSTC|RUSTDOC|RUSTFLAGS|MBX)[^=]*' || true)

corpora=("$@")
((${#corpora[@]})) || corpora=(moq rust2)
# Validate all names before using any as a scratch directory to remove.
for name in "${corpora[@]}"; do
    if ((pairs)) && [[ $name != moq && $name != rust2 ]]; then
        die "--cold-pairs supports moq and rust2"
    fi
    case $name in
        moq | rust2 | links | rind | tokio | quinn) ;;
        moq-pro) require_moq_pro ;;
        *) die "unknown corpus $name" ;;
    esac
done

cargo build --manifest-path "$root/Cargo.toml" --release --locked -q -p vango -p vangod -p vango-shim
release=$(cargo metadata --manifest-path "$root/Cargo.toml" --format-version 1 --no-deps | jq -r .target_directory)/release
clippy=$(command -v clippy-driver) || die "no clippy-driver on PATH"
ticks=$(getconf CLK_TCK)

# Usage: corpus <name>; sets $src and the packages to test.
corpus() {
    local spec
    case $1 in
        moq)
            spec=$(moq_spec)
            checkout_moq "$spec" "$src"
            # nextest's profile has no cargo equivalent; the packages are the same.
            mapfile -t packages < <(jq -r '.test[] | select(startswith("--package="))' <<<"$spec")
            ;;
        rust2)
            copy_tree "$root" "$src"
            packages=(--package=vango --package=vango-cache --package=vango-exec --package=vango-shim --package=vangod)
            ;;
        rind | tokio | quinn | moq-pro)
            consumer_corpus "$1"
            if [[ $1 == rind ]]; then
                packages+=(--profile test-fast)
            fi
            ;;
    esac
    # Vango reads manifests beyond the packages Cargo builds for this host.
    (cd "$src" && cargo fetch --locked -q)
}

# Use the same cgroup CPU and unscaled user + kernel counters as vango-shim.sh.
count_build() {
    local label=$1
    shift
    mkdir "$cgroup/build"
    # shellcheck disable=SC2016 # The build shell joins its own cgroup.
    measure_raw "$label" instructions bash -ec 'echo "$BASHPID" >"$1/cgroup.procs"; shift; exec "$@"' build "$cgroup/build" "$@"
    cpu build >"$scratch/$label.cpu"
    instructions "$scratch/$label.perf" >"$scratch/$label.giga"
}

run_pairs() {
    local round tool order socket runner=measure
    if $counters; then
        local -x CARGO_BUILD_JOBS=32 XDG_CACHE_HOME=$scratch/xdg
        runner=count_build
    fi
    local -x CARGO_PROFILE_DEV_OPT_LEVEL=0
    if [[ -n $pair_flags ]]; then local -x RUSTFLAGS=$pair_flags; fi
    for ((round = 1; round <= pairs; round++)); do
        order=(vango cargo)
        if ((round % 2 == 0)); then order=(cargo vango); fi
        if $counters; then
            rm -rf "$scratch/xdg"
            store=$(mktemp -d "$HOME/.cache/vango-tail.XXXXXX")
            socket=$sockets/vango.sock
            start_daemon
        else
            socket=$sockets/cold-$round.sock
            start "cold-$round"
        fi
        for tool in "${order[@]}"; do
            if [[ $tool == cargo ]]; then
                "$runner" "cargo $round" env CARGO_TARGET_DIR="$scratch/cargo-target" cargo test --timings --no-run --locked "${packages[@]}"
                mv "$scratch/cargo-target/cargo-timings/cargo-timing.html" "$scratch/cargo-$round.html"
            else
                "$runner" "vango $round" "${vango[@]}" --socket "$socket"
                if $counters; then
                    "$release/vangod" --socket "$socket" flush >/dev/null
                    stop_daemon
                    cpu daemon >"$scratch/daemon $round.cpu"
                    instructions "$scratch/daemon.perf" >"$scratch/daemon $round.giga"
                    mv "$scratch/daemon.perf" "$scratch/daemon $round.perf"
                    rm -rf "$store" "$socket"
                fi
                (cd "$src" && "$release/vango" explain --json) >"$scratch/cold-$round.json"
                cp "$src/target/vango/debug/vango-tests.json" "$scratch/launch-$round.json"
                jq -e '(.incomplete == false) and (.actions | length > 0) and
                    all(.actions[]; .outcome == "no_observation" or
                        (.kind == "script" and .outcome == "trace_unavailable"))' \
                    "$scratch/cold-$round.json" >/dev/null || die "expected a complete, cold vango trace"
            fi
        done
        stop_daemons
        rm -rf "$scratch/cargo-target" "$src/target/vango" "$scratch/cold-$round"
    done
}

# Each driver starts with an empty target and its own cache. Only vango relocates.
run_consumer() {
    local driver
    # Hyperfine misses CPU time of detached shim children. Inherit perf's
    # task clock alongside the instruction counters for all three drivers.
    local perf_events=instructions:u,task-clock
    local -x CARGO_INCREMENTAL=0 XDG_RUNTIME_DIR=$sockets XDG_CACHE_HOME=$scratch/xdg
    local -a command
    cp "$src/$hub" "$scratch/original"
    cp "$scratch/original" "$scratch/edited"
    "$bench/edit.sh" "$scratch/edited" "$body"
    for driver in vango cargo shim; do
        case $driver in
            vango)
                start native
                command=("$release/vango" test --no-clippy --allow-warnings "${extra[@]}" --socket "$sockets/native.sock")
                ;;
            cargo) command=(cargo test --locked --no-fail-fast) ;;
            shim)
                start vango
                command=(env RUSTC_WRAPPER="$release/vango-shim" cargo test --locked --no-fail-fast)
                ;;
        esac
        command+=("${packages[@]}")
        measure "$driver cold" "${command[@]}" --no-run
        measure "$driver no-op" "${command[@]}" --no-run
        rm -rf "$src/target"
        measure "$driver wiped" "${command[@]}" --no-run
        if [[ $driver == shim ]]; then
            # The wrapper can compile locally if it cannot reach the daemon.
            "$release/vangod" --socket "$sockets/vango.sock" stats --json >"$scratch/shim-stats.json"
            jq -e '.local_hits > 0' "$scratch/shim-stats.json" >/dev/null || die "shim restored no actions"
        fi
        # Keep the real test status for parity, including failures.
        # shellcheck disable=SC2016
        measure "$driver test-run" sh -c '"$@"; echo $? >"$0"' "$scratch/$driver.status" "${command[@]}"
        cp "$scratch/edited" "$src/$hub"
        measure "$driver edit" "${command[@]}" --no-run
        rm -rf "$src/target"
        cp "$scratch/original" "$src/$hub"
        if [[ $driver == vango ]]; then
            cp -a "$src" "$scratch/relocated"
            (
                src=$scratch/relocated
                export CARGO_HOME=$scratch/home
                (cd "$src" && cargo fetch --locked -q)
                measure "vango cross-root" "${command[@]}" --no-run
            )
        fi
        stop_daemons
    done
    echo >>"$report"
    for driver in shim vango; do
        python3 -I "$bench/vango-parity.py" --labels cargo "$driver" --diff "$scratch/$driver.diff" \
            "$scratch/cargo test-run.log" "$(cat "$scratch/cargo.status")" \
            "$scratch/$driver test-run.log" "$(cat "$scratch/$driver.status")" |
            tee -a "$report" || diverged+=("$name/$driver")
    done
}

run_corpus() {
    local name=$1
    local base=$root/.tmp/vango-bench
    if ((pairs)); then base+=/cold-pairs; fi
    local store_root
    scratch=$base/$name
    src=$scratch/src
    report=$scratch/report.md
    rm -rf "$scratch"
    mkdir -p "${scratch%/*}"
    mkdir -m 700 "$scratch"
    corpus "$name"
    local lint=("$release/vango" test --no-run "${packages[@]}")
    local vango=("${lint[@]}" --no-clippy --allow-warnings)
    local a=(--socket "$sockets/a.sock") b=(--socket "$sockets/b.sock")

    if ! $counters; then
        {
            echo "# vango on $name, $(date -u +%F)"
            echo
            echo "| run | instructions (G) | CPU-s | daemon CPU-s | wall s |"
            echo "| --- | ---: | ---: | ---: | ---: |"
        } >"$report"
    fi
    if ((pairs)); then
        run_pairs
        return
    fi
    if [[ $name == tokio || $name == quinn ]]; then
        run_consumer
        return
    fi
    start_peers
    export CARGO_TARGET_DIR=$scratch/cargo-target
    measure "cargo cold" cargo test --no-run --locked "${packages[@]}"
    measure "cargo clippy" env RUSTC_WORKSPACE_WRAPPER="$clippy" cargo test --no-run --locked "${packages[@]}"
    unset CARGO_TARGET_DIR
    measure "vango cold" "${vango[@]}" "${a[@]}"
    # Later builds rotate the local history. Keep the cold trace in the private scratch directory.
    (cd "$src" && "$release/vango" explain --json) >"$scratch/cold-trace.json"
    measure "vango no-op" "${vango[@]}" "${a[@]}"
    rm -rf "$src/target/vango"
    measure "vango warm, own daemon" "${vango[@]}" "${a[@]}"
    rm -rf "$src/target/vango"
    measure "vango warm, peer over hub" "${vango[@]}" "${b[@]}"
    measure "vango clippy" "${lint[@]}" --allow-warnings "${a[@]}"
    rm -rf "$src/target/vango"
    measure "vango clippy deny, wiped target" "${lint[@]}" "${a[@]}"

    # Parity: the same tests pass, fail, and are ignored under both tools, in the same targets. Neither
    # run's exit status is ignored: vango-parity.py fails on a crash, on a different status, and on no tests.
    local cargo_status=0 vango_status=0
    (cd "$src" && CARGO_TARGET_DIR=$scratch/cargo-target cargo test --locked --no-fail-fast "${packages[@]}") \
        >"$scratch/cargo-test.log" 2>&1 || cargo_status=$?
    (cd "$src" && "$release/vango" test --no-clippy --allow-warnings "${packages[@]}" "${a[@]}") \
        >"$scratch/vango-test.log" 2>&1 || vango_status=$?
    {
        echo
        python3 -I "$bench/vango-parity.py" --diff "$scratch/parity.diff" \
            "$scratch/cargo-test.log" "$cargo_status" "$scratch/vango-test.log" "$vango_status"
    } | tee -a "$report" || diverged+=("$name")
    stop_daemons
}

# Usage: links_arm <unified|per-target>; a fresh daemon and target for each, so every row is the arm's own.
links_arm() {
    local arm=$1 linker=()
    # vango shares a binary only among links through a C compiler driver it recognizes by name, so a
    # wrapper under another name links each target alone, as before unified binaries, with the same
    # single-threaded lld.
    [[ $arm == per-target ]] && linker=(env "$link_var=$scratch/bin/bench-g++")
    local vango=("${linker[@]}" "$release/vango" test --no-clippy --allow-warnings "${packages[@]}" --socket "$sockets/$arm.sock")
    git -C "$src" checkout -q -- .
    rm -rf "$src/target/vango"
    start "$arm"
    measure "$arm test-build" "${vango[@]}" --no-run
    # The exit status goes to a file for the parity check, which fails on a crash. The script runs in sh.
    # shellcheck disable=SC2016
    measure "$arm test-run" sh -c '"$@"; echo $? >"$0"' "$scratch/$arm.status" "${vango[@]}"
    "$bench/edit.sh" "$src/$(moq_spec | jq -r .hub)"
    measure "$arm test-edit" "${vango[@]}" --no-run
    jq -r '[.[].executable] | unique | length' "$src/target/vango/debug/vango-tests.json" >"$scratch/$arm.binaries"
    stop_daemons
}

run_links() {
    scratch=$root/.tmp/vango-bench/links
    src=$scratch/src
    report=$scratch/report.md
    rm -rf "$scratch"
    mkdir -p "$scratch/bin"
    corpus moq
    printf '#!/bin/sh\nexec cc "$@"\n' >"$scratch/bin/bench-g++"
    chmod +x "$scratch/bin/bench-g++"
    local triple
    triple=$(rustc -vV | sed -n 's/^host: //p')
    triple=${triple^^}
    link_var=CARGO_TARGET_${triple//-/_}_LINKER
    {
        echo "# vango test linking on moq, $(date -u +%F)"
        echo
        echo "| run | instructions (G) | CPU-s | daemon CPU-s | wall s |"
        echo "| --- | ---: | ---: | ---: | ---: |"
    } >"$report"
    # As CI builds tests, and as the build benchmark's test scenarios do.
    export CARGO_INCREMENTAL=0
    links_arm unified
    links_arm per-target
    unset CARGO_INCREMENTAL
    {
        echo
        for arm in unified per-target; do
            echo "$arm: $(cat "$scratch/$arm.binaries") test executables."
        done
        python3 -I "$bench/vango-parity.py" --labels unified per-target --diff "$scratch/parity.diff" \
            "$scratch/unified test-run.log" "$(cat "$scratch/unified.status")" \
            "$scratch/per-target test-run.log" "$(cat "$scratch/per-target.status")"
    } | tee -a "$report" || diverged+=(links)
}

init_daemons
diverged=()
for name in "${corpora[@]}"; do
    case $name in
        links) run_links ;;
        *) run_corpus "$name" ;;
    esac
done
((${#diverged[@]} == 0)) || die "test parity failed on: ${diverged[*]}; see .tmp/vango-bench/<corpus>/report.md"
