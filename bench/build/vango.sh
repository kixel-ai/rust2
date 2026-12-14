#!/usr/bin/env bash
# Measures vango against cargo on a test build, in retired instructions: cargo, then vango cold, a no-op
# rebuild, a wiped target restored from its own daemon, the same restored by a peer daemon from the first
# one's hub, and clippy-driver lint runs warning and then denying warnings. Then checks that `vango test`
# passes and fails exactly the tests `cargo test` does, exiting non-zero when it does not. `links` instead
# measures moq's test-build, test-run, and test-edit with unified test binaries against per-target links.
# Usage: vango.sh [moq|rust2|rind|moq-pro|links]... (default: moq rust2)
#
# moq is corpus.toml's pin with its test packages; rust2 is this checkout's vango crates. Results land in
# .tmp/vango-bench/<name>/report.md. It enters the build-bench shell itself.
set -euo pipefail

bench=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$bench/../.." && pwd)
if [[ -z ${RUST2_BENCH_NIGHTLY:-} ]]; then
    exec nix develop "$root#build-bench" --command "$bench/vango.sh" "$@"
fi

# shellcheck source=bench/build/vango-lib.sh
source "$bench/vango-lib.sh"

# Cargo's own environment, as an outer cargo or cache shim set it, would change what either tool builds.
while IFS= read -r name; do
    unset "$name"
done < <(env | grep -oE '^(CARGO|RUSTC|RUSTDOC|RUSTFLAGS|MBX)[^=]*' || true)

corpora=("$@")
((${#corpora[@]})) || corpora=(moq rust2)
# Validate all names before using any as a scratch directory to remove.
for name in "${corpora[@]}"; do
    case $name in
        moq | rust2 | links | rind) ;;
        moq-pro) require_moq_pro ;;
        *) die "unknown corpus $name" ;;
    esac
done

cargo build --manifest-path "$root/Cargo.toml" --release --locked -q -p vango -p vangod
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
            packages=(--package=vango --package=vango-cache --package=vango-shim --package=vangod)
            ;;
        rind | moq-pro)
            consumer_corpus "$1"
            if [[ $1 == rind ]]; then
                packages+=(--profile test-fast)
            fi
            ;;
    esac
}

run_corpus() {
    local name=$1
    scratch=$root/.tmp/vango-bench/$name
    src=$scratch/src
    report=$scratch/report.md
    daemons=()
    rm -rf "$scratch"
    # vangod refuses a socket directory others can write, whatever the umask.
    mkdir -p "${scratch%/*}"
    mkdir -m 700 "$scratch"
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

    # Parity: the same tests pass, fail, and are ignored under both tools, in the same targets. Neither
    # run's exit status is ignored: vango-parity.py fails on a crash, on a different status, and on no tests.
    local cargo_status=0 vango_status=0
    (cd "$src" && CARGO_TARGET_DIR=$scratch/cargo-target cargo test --locked --no-fail-fast "${packages[@]}") \
        >"$scratch/cargo-test.log" 2>&1 || cargo_status=$?
    (cd "$src" && "$release/vango" test --no-fail-fast "${packages[@]}" "${a[@]}") \
        >"$scratch/vango-test.log" 2>&1 || vango_status=$?
    {
        echo
        python3 -I "$bench/vango-parity.py" --diff "$scratch/parity.diff" \
            "$scratch/cargo-test.log" "$cargo_status" "$scratch/vango-test.log" "$vango_status"
    } | tee -a "$report" || diverged+=("$name")
    for pid in "${daemons[@]}"; do
        kill "$pid"
    done
    wait 2>/dev/null || true
}

# Usage: links_arm <unified|per-target>; a fresh daemon and target for each, so every row is the arm's own.
links_arm() {
    local arm=$1 linker=()
    # vango shares a binary only among links through a C compiler driver it recognizes by name, so a
    # wrapper under another name links each target alone, as before unified binaries, with the same
    # single-threaded lld.
    [[ $arm == per-target ]] && linker=(env "$link_var=$scratch/bin/cc-alone")
    local vango=("${linker[@]}" "$release/vango" test "${packages[@]}" --socket "$scratch/run/$arm.sock")
    git -C "$src" checkout -q -- .
    rm -rf "$src/target/vango"
    start "$arm"
    measure "$arm test-build" "${vango[@]}" --no-run
    # The exit status goes to a file for the parity check, which fails on a crash. The script runs in sh.
    # shellcheck disable=SC2016
    measure "$arm test-run" sh -c '"$@"; echo $? >"$0"' "$scratch/$arm.status" "${vango[@]}" --no-fail-fast
    "$bench/run.sh" edit "$src/$(moq_spec | jq -r .hub)"
    measure "$arm test-edit" "${vango[@]}" --no-run
    jq -r '[.[].executable] | unique | length' "$src/target/vango/debug/vango-tests.json" >"$scratch/$arm.binaries"
    kill "${daemons[-1]}"
    wait "${daemons[-1]}" 2>/dev/null || true
    unset 'daemons[-1]'
}

run_links() {
    scratch=$root/.tmp/vango-bench/links
    src=$scratch/src
    report=$scratch/report.md
    daemons=()
    rm -rf "$scratch"
    mkdir -p "$scratch/bin"
    mkdir -m 700 "$scratch/run"
    corpus moq
    # vango reads sources cargo has unpacked; the vango-against-cargo run gets them from its cargo build.
    (cd "$src" && cargo fetch --locked -q)
    printf '#!/bin/sh\nexec cc "$@"\n' >"$scratch/bin/cc-alone"
    chmod +x "$scratch/bin/cc-alone"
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

trap 'for pid in "${daemons[@]}"; do kill "$pid" 2>/dev/null || true; done' EXIT
diverged=()
for name in "${corpora[@]}"; do
    case $name in
        links) run_links ;;
        *) run_corpus "$name" ;;
    esac
done
((${#diverged[@]} == 0)) || die "test parity failed on: ${diverged[*]}; see .tmp/vango-bench/<corpus>/report.md"
