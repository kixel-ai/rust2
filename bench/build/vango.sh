#!/usr/bin/env bash
# Measures vango against cargo on a test build, in retired instructions: cargo, then vango cold, a no-op
# rebuild, a wiped target restored from its own daemon, the same restored by a peer daemon from the first
# one's hub, and clippy-driver lint runs warning and then denying warnings. Then checks that `vango test`
# passes and fails exactly the tests `cargo test` does. `links` instead measures moq's test-build,
# test-run, and test-edit with unified test binaries against per-target links.
# Usage: vango.sh [moq|rust2|links]... (default: moq rust2)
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
            while IFS= read -r -d '' file; do
                mkdir -p "$src/$(dirname "$file")"
                cp -P "$root/$file" "$src/$file"
            done < <(git -C "$root" ls-files -z)
            packages=(--package=vango --package=vango-cache --package=vango-shim --package=vangod)
            ;;
        *) die "unknown corpus $1" ;;
    esac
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
    measure "$arm test-run" sh -c '"$@" || true' sh "${vango[@]}" --no-fail-fast
    outcomes "$scratch/$arm test-run.log" >"$scratch/$arm.txt"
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
            echo "$arm: $(wc -l <"$scratch/$arm.txt") tests ($(grep -c ' FAILED$' "$scratch/$arm.txt" || true) failed) in $(cat "$scratch/$arm.binaries") test executables."
        done
        if diff -u "$scratch/unified.txt" "$scratch/per-target.txt" >"$scratch/parity.diff"; then
            echo "Every test has the same outcome."
        else
            echo "Outcomes differ; see parity.diff."
        fi
    } | tee -a "$report"
}

trap 'for pid in "${daemons[@]}"; do kill "$pid" 2>/dev/null || true; done' EXIT
corpora=("$@")
((${#corpora[@]})) || corpora=(moq rust2)
for name in "${corpora[@]}"; do
    case $name in
        links) run_links ;;
        *) run_corpus "$name" ;;
    esac
done
