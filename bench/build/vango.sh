#!/usr/bin/env bash
# Measures vango against cargo on a test build, in retired instructions: cargo, then vango cold, a no-op
# rebuild, a wiped target restored from its own daemon, the same restored by a peer daemon from the first
# one's hub, and clippy-driver lint runs warning and then denying warnings. Then checks that `vango test`
# passes and fails exactly the tests `cargo test` does. Usage: vango.sh [moq|rust2]... (default: both)
#
# moq is corpus.toml's pin with its test packages; rust2 is this checkout's vango crates. Results land in
# .tmp/vango-bench/<corpus>/report.md. It enters the build-bench shell itself.
set -euo pipefail

bench=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$bench/../.." && pwd)
if [[ -z ${RUST2_BENCH_NIGHTLY:-} ]]; then
    exec nix develop "$root#build-bench" --command "$bench/vango.sh" "$@"
fi

die() {
    echo "vango.sh: $*" >&2
    exit 1
}

# Cargo's own environment, as an outer cargo or cache shim set it, would change what either tool builds.
while IFS= read -r name; do
    unset "$name"
done < <(env | grep -oE '^(CARGO|RUSTC|RUSTDOC|RUSTFLAGS|MBX)[^=]*' || true)

cargo build --manifest-path "$root/Cargo.toml" --release --locked -q -p vango -p vangod
release=$(cargo metadata --manifest-path "$root/Cargo.toml" --format-version 1 --no-deps | jq -r .target_directory)/release
clippy=$(command -v clippy-driver) || die "no clippy-driver on PATH"
ticks=$(getconf CLK_TCK)

# Usage: corpus <name>; sets $src and the packages to test.
corpus() {
    local spec
    case $1 in
        moq)
            spec=$(taplo get -f "$bench/corpus.toml" -o json | jq -c '.corpus[] | select(.name == "moq")')
            local cache=/var/tmp/rust2-bench-$USER/src/moq rev
            rev=$(jq -r .rev <<<"$spec")
            if [[ -d $cache/.git ]] && git -C "$cache" cat-file -e "$rev^{commit}" 2>/dev/null; then
                git clone -q --shared --no-checkout "$cache" "$src"
            else
                git clone -q --no-checkout "$(jq -r .git <<<"$spec")" "$src"
            fi
            git -C "$src" -c advice.detachedHead=false checkout -q "$rev"
            # nextest's profile has no cargo equivalent; the packages are the same.
            mapfile -t packages < <(jq -r '.test[] | select(startswith("--package="))' <<<"$spec")
            ;;
        rust2)
            while IFS= read -r -d '' file; do
                mkdir -p "$src/$(dirname "$file")"
                cp -P "$root/$file" "$src/$file"
            done < <(git -C "$root" ls-files -z)
            packages=(--package=vango --package=vango-cache --package=vango-shim --package=vangod)
            ;;
        *) die "unknown corpus $1" ;;
    esac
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

# Usage: outcomes <log>; each test's name and result, sorted, from libtest's output.
outcomes() {
    sed -n 's/^test \(.*\) \.\.\. \(ok\|FAILED\|ignored\)\(, .*\)\?$/\1 \2/p' "$1" | sort
}

run_corpus() {
    local name=$1
    scratch=$root/.tmp/vango-bench/$name
    src=$scratch/src
    report=$scratch/report.md
    daemons=()
    rm -rf "$scratch"
    # vangod refuses a socket directory others can write, whatever the umask.
    mkdir -p "$scratch"
    mkdir -m 700 "$scratch/run"
    corpus "$name"
    local vango=("$release/vango" test --no-run "${packages[@]}")
    local a=(--socket "$scratch/run/a.sock") b=(--socket "$scratch/run/b.sock")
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

    {
        echo "# vango on $name, $(date -u +%F)"
        echo
        echo "| run | instructions (G) | CPU-s | daemon CPU-s | wall s |"
        echo "| --- | ---: | ---: | ---: | ---: |"
    } >"$report"
    export CARGO_TARGET_DIR=$scratch/cargo-target
    measure "cargo cold" cargo test --no-run --locked "${packages[@]}"
    measure "cargo clippy" env RUSTC_WORKSPACE_WRAPPER="$clippy" cargo test --no-run --locked "${packages[@]}"
    unset CARGO_TARGET_DIR
    measure "vango cold" "${vango[@]}" "${a[@]}"
    measure "vango no-op" "${vango[@]}" "${a[@]}"
    rm -rf "$src/target/vango"
    measure "vango warm, own daemon" "${vango[@]}" "${a[@]}"
    rm -rf "$src/target/vango"
    measure "vango warm, peer over hub" "${vango[@]}" "${b[@]}"
    measure "vango clippy" env RUSTC_WORKSPACE_WRAPPER="$clippy" "${vango[@]}" "${a[@]}"
    rm -rf "$src/target/vango"
    measure "vango clippy deny, wiped target" env RUSTC_WORKSPACE_WRAPPER="$clippy" CARGO_BUILD_WARNINGS=deny \
        "${vango[@]}" "${a[@]}"

    # Parity: the same tests pass, fail, and are ignored under both tools.
    (cd "$src" && CARGO_TARGET_DIR=$scratch/cargo-target cargo test --locked --no-fail-fast "${packages[@]}") \
        >"$scratch/cargo-test.log" 2>&1 || true
    (cd "$src" && "$release/vango" test --no-fail-fast "${packages[@]}" "${a[@]}") \
        >"$scratch/vango-test.log" 2>&1 || true
    outcomes "$scratch/cargo-test.log" >"$scratch/cargo-test.txt"
    outcomes "$scratch/vango-test.log" >"$scratch/vango-test.txt"
    {
        echo
        echo "Tests under cargo: $(wc -l <"$scratch/cargo-test.txt") ($(grep -c ' FAILED$' "$scratch/cargo-test.txt" || true) failed)."
        echo "Tests under vango: $(wc -l <"$scratch/vango-test.txt") ($(grep -c ' FAILED$' "$scratch/vango-test.txt" || true) failed)."
        if diff -u "$scratch/cargo-test.txt" "$scratch/vango-test.txt" >"$scratch/parity.diff"; then
            echo "Every test has the same outcome."
        else
            echo "Outcomes differ; see parity.diff."
        fi
    } | tee -a "$report"
    for pid in "${daemons[@]}"; do
        kill "$pid"
    done
    wait 2>/dev/null || true
}

trap 'for pid in "${daemons[@]}"; do kill "$pid" 2>/dev/null || true; done' EXIT
corpora=("$@")
((${#corpora[@]})) || corpora=(moq rust2)
for name in "${corpora[@]}"; do
    run_corpus "$name"
done
