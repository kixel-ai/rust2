#!/usr/bin/env bash
# Measures vango's test cost, in retired instructions, with third-party target dependencies at each
# opt-level: a cold `vango test --no-run` into an empty daemon (test-build), the tests run (test-run), and a
# rebuild after an edit to a crate most of the build depends on, every dependency restored (test-edit). Each
# level is an explicit `[profile.dev.package."*"] opt-level` appended to the corpus's workspace manifest, so
# the numbers hold whatever vango's own default is, and a cargo a test runs on a workspace of its own never
# sees it; build scripts, proc macros, and their dependencies stay at their `build-override` level, and named
# `package.<name>` overrides win as always. Everything builds without incremental compilation, as CI does.
#
# Usage: vango-opt.sh [moq|rust2|rust2-ffi|rind|tokio|quinn|moq-pro]... (default: moq rust2 rust2-ffi rind)
# Levels: VANGO_OPT_LEVELS (default "0 1 2"), where `default` leaves the manifest as it is, measuring vango's
# own default; it alone leaves alone what reads the manifest's profiles, such as rust2-ffi's glue. moq-pro needs MOQ_PRO_DIR, a local moq.pro checkout, since
# the repository is private and is never cloned here. Results land in .tmp/vango-opt/<corpus>/report.md and
# .tmp/vango-opt/summary.md. It enters the build-experiments shell itself.
set -euo pipefail

bench=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$bench/../.." && pwd)
if [[ -z ${RUST2_BENCH_EXPERIMENTS:-} ]]; then
    exec nix develop "$root#build-experiments" --command "$bench/vango-opt.sh" "$@"
fi

# shellcheck source=bench/build/vango-lib.sh
source "$bench/vango-lib.sh"

while IFS= read -r name; do
    unset "$name"
done < <(env | grep -oE '^(CARGO|RUSTC|RUSTDOC|RUSTFLAGS|MBX)[^=]*' || true)

corpora=("$@")
((${#corpora[@]})) || corpora=(moq rust2 rust2-ffi rind)
# Every name is checked before any run deletes its scratch directory, which the name is part of.
for name in "${corpora[@]}"; do
    case $name in
        moq | rust2 | rust2-ffi | rind | tokio | quinn) ;;
        moq-pro)
            require_moq_pro
            ;;
        *) die "unknown corpus $name; expected moq, rust2, rust2-ffi, rind, tokio, quinn, or moq-pro" ;;
    esac
done

cargo build --manifest-path "$root/Cargo.toml" --release --locked -q -p vango -p vangod
release=$(cargo metadata --manifest-path "$root/Cargo.toml" --format-version 1 --no-deps | jq -r .target_directory)/release
ticks=$(getconf CLK_TCK)
read -ra levels <<<"${VANGO_OPT_LEVELS:-0 1 2}"

# Usage: corpus <name>; fills $src, and sets the packages to test, the manifest, the extra test flags, and
# the hub file and optional function body for test-edit; $workspace is the workspace manifest, relative to $src.
corpus() {
    workspace=Cargo.toml
    manifest=()
    extra=()
    body=
    case $1 in
        moq)
            local spec
            spec=$(moq_spec)
            checkout_moq "$spec" "$src"
            mapfile -t packages < <(jq -r '.test[] | select(startswith("--package="))' <<<"$spec")
            hub=rs/moq-net/src/lib.rs
            ;;
        rust2)
            copy_tree "$root" "$src"
            packages=(--package=vango --package=vango-cache --package=vango-exec --package=vango-shim --package=vangod
                --package=rust2-ir --package=rust2-c --package=rust2-std --package=rust2-pack)
            hub=vango/crates/vango-cache/src/lib.rs
            ;;
        rust2-ffi)
            # The stable exporter and its integration tests.
            copy_tree "$root" "$src"
            packages=(--package=rust2-ffi --package=rust2-ffi-tests)
            hub=ffi/ir/src/lib.rs
            ;;
        rind | tokio | quinn | moq-pro)
            consumer_corpus "$1"
            if [[ $1 == tokio || $1 == quinn ]]; then extra=(--host); fi
            if [[ $1 == moq-pro ]]; then
                echo "moq.pro at $(git -C "$MOQ_PRO_DIR" rev-parse HEAD), with its worktree's edits." >"$scratch/rev"
            fi
            ;;
    esac
    [[ -f $src/$hub ]] || die "$1 has no hub $hub"
    # vango reads the sources cargo unpacks.
    cargo fetch --locked -q --manifest-path "$src/$workspace"
}

# Usage: outcomes <log>; how many tests passed and failed, from libtest's output.
outcomes() {
    local passed failed
    passed=$(grep -cE '^test .* \.\.\. ok$' "$1" || true)
    failed=$(grep -cE '^test .* \.\.\. FAILED$' "$1" || true)
    echo "$passed $failed"
}

# Usage: instructions <label>; the run's retired instructions, in billions.
instructions() {
    local count
    count=$(counted "$1")
    ((count)) || die "no instruction counters on this host"
    echo $(((count + 500000000) / 1000000000))
}

run_corpus() {
    local name=$1 level
    local store_root
    scratch=$root/.tmp/vango-opt/$name
    src=$scratch/src
    report=$scratch/report.md
    rm -rf "$scratch"
    mkdir -p "${scratch%/*}"
    mkdir -m 700 "$scratch"
    corpus "$name"
    cp "$src/$hub" "$scratch/hub.orig"
    cp "$src/$workspace" "$scratch/workspace.orig"
    {
        echo "# vango third-party opt-level on $name, $(date -u +%F)"
        echo
        [[ ! -f $scratch/rev ]] || { cat "$scratch/rev" && echo; }
        echo "| run | instructions (G) | CPU-s | daemon CPU-s | wall s |"
        echo "| --- | ---: | ---: | ---: | ---: |"
    } >"$report"
    export CARGO_INCREMENTAL=0
    for level in "${levels[@]}"; do
        cp "$scratch/workspace.orig" "$src/$workspace"
        [[ $level == default ]] || printf '\n[profile.dev.package."*"]\nopt-level = %s\n' "$level" >>"$src/$workspace"
        start "o$level"
        export CARGO_TARGET_DIR=$scratch/target-o$level
        local vango=("$release/vango" test --no-clippy --allow-warnings "${extra[@]}" "${manifest[@]}" "${packages[@]}"
            --socket "$sockets/o$level.sock")
        cp "$scratch/hub.orig" "$src/$hub"
        measure "o$level test-build" "${vango[@]}" --no-run
        # A failed test exits nonzero, and its count is in the summary.
        measure "o$level test-run" bash -c "$(printf '%q ' "${vango[@]}") || true"
        "$bench/edit.sh" "$src/$hub" "$body"
        measure "o$level test-edit" "${vango[@]}" --no-run
        cp "$scratch/hub.orig" "$src/$hub"
        read -r passed failed < <(outcomes "$scratch/o$level test-run.log")
        jq -nc --arg corpus "$name" --arg level "$level" --argjson build "$(instructions "o$level test-build")" \
            --argjson run "$(instructions "o$level test-run")" --argjson edit "$(instructions "o$level test-edit")" \
            --argjson passed "$passed" --argjson failed "$failed" \
            '{$corpus, $level, $build, $run, $edit, $passed, $failed}' >>"$root/.tmp/vango-opt/results.jsonl"
        stop_daemons
        unset CARGO_TARGET_DIR
    done
    unset CARGO_INCREMENTAL
}

summary() {
    jq -rs '
        def pct(a; b): if b == 0 then "n/a" else ((a - b) * 1000 / b | round / 10 | tostring) + "%" end;
        (map(select(.level == "0")) | map({key: .corpus, value: .}) | from_entries) as $base
        | "| corpus | level | test-build G | test-edit G | test-run G | passed | failed | cold (build + run) | warm (edit + run) |",
          "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
          (.[] | . as $r | $base[.corpus] as $b
            | "| \(.corpus) | \(.level) | \(.build) | \(.edit) | \(.run) | \(.passed) | \(.failed)"
              + " | \(.build + .run) (\(if $b then pct(.build + .run; $b.build + $b.run) else "n/a" end))"
              + " | \(.edit + .run) (\(if $b then pct(.edit + .run; $b.edit + $b.run) else "n/a" end)) |")
    ' "$root/.tmp/vango-opt/results.jsonl" | tee "$root/.tmp/vango-opt/summary.md"
}

init_daemons
mkdir -p "$root/.tmp/vango-opt"
rm -f "$root/.tmp/vango-opt/results.jsonl"
for name in "${corpora[@]}"; do
    run_corpus "$name"
done
summary
