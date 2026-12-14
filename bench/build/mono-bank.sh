#!/usr/bin/env bash
# Measures workspace-wide sharing of generic instances under vango on the pinned nightly, in retired
# instructions: rustc's default for an unoptimized build (`-Z share-generics=yes`, which reuses an instance any
# loaded crate exported), the same with sharing off, and a generated mono-bank crate every workspace library
# loads, which pre-instantiates the third-party instances that workspace compiles still codegen.
# Usage: mono-bank.sh [moq|rust2]... (default: both)
#
# Per corpus, a census first builds the tests with cargo through mono-rustc.sh, listing each compile's mono
# items with sharing on and off. mono_bank.py turns the external instances that name only third-party types
# into the bank, rustc's errors prune what no path can name, every workspace library gains the bank as a
# dependency and an `extern crate`, and a third census lists what the bank leaves each compile. Each arm, and
# a repeat of the first as an A/A control, then runs on a fresh daemon and target: `test-build` cold without
# incremental compilation, as CI builds, `test-edit` after an edit to the hub, `test-restore` from the daemon
# into a wiped target, then, on a second fresh daemon, `build` cold with incremental compilation and the
# `edit-leaf` and `edit-hub` rebuilds. Results land in /var/tmp/rust2-bench-$USER/mono-bank/<corpus>/report.md,
# outside the checkout: vangod refuses a store below a directory others can write, which a umask of 002 leaves.
set -euo pipefail

bench=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$bench/../.." && pwd)
if [[ -z ${RUST2_BENCH_NIGHTLY:-} ]]; then
    exec nix develop "$root#build-bench" --command "$bench/mono-bank.sh" "$@"
fi

# shellcheck source=bench/build/vango-lib.sh
source "$bench/vango-lib.sh"

# Each name becomes a directory run_corpus deletes, so only a known corpus passes.
corpora=("$@")
((${#corpora[@]})) || corpora=(moq rust2)
for name in "${corpora[@]}"; do
    [[ $name == moq || $name == rust2 ]] || die "unknown corpus '$name'; expected moq or rust2"
done

# Cargo's own environment, as an outer cargo or cache shim set it, would change what either tool builds.
while IFS= read -r name; do
    unset "$name"
done < <(env | grep -oE '^(CARGO|RUSTC|RUSTDOC|RUSTFLAGS|MBX)[^=]*' || true)

cargo build --manifest-path "$root/Cargo.toml" --release --locked -q -p vango -p vangod
release=$(cargo metadata --manifest-path "$root/Cargo.toml" --format-version 1 --no-deps | jq -r .target_directory)/release
ticks=$(getconf CLK_TCK)
umask 022
# A private Cargo home, as run.sh uses, so no user configuration (such as `incremental = false`) applies.
export CARGO_HOME=/var/tmp/rust2-bench-$USER/mono-bank-cargo-home
export PATH=$RUST2_BENCH_NIGHTLY:$PATH
mkdir -p "$CARGO_HOME"

# Usage: corpus <name> <dir>; checks the corpus out into <dir>, as a git checkout to reset edits against, and
# sets the test packages, the `build` arguments, the leaf and hub crate roots, and the bank's directory.
corpus() {
    local spec
    case $1 in
        moq)
            spec=$(moq_spec)
            checkout_moq "$spec" "$2"
            mapfile -t packages < <(jq -r '.test[] | select(startswith("--package="))' <<<"$spec")
            mapfile -t build < <(jq -r '.args[]' <<<"$spec")
            leaf=$(jq -r .leaf <<<"$spec")
            hub=$(jq -r .hub <<<"$spec")
            bank=rs/mono-bank
            ;;
        rust2)
            while IFS= read -r -d '' file; do
                mkdir -p "$2/$(dirname "$file")"
                cp -P "$root/$file" "$2/$file"
            done < <(git -C "$root" ls-files -z)
            git -C "$2" init -q
            git -C "$2" add -A
            git -C "$2" -c user.name=bench -c user.email=bench@localhost commit -q -m corpus
            packages=(--package=vango --package=vango-cache --package=vango-shim --package=vangod)
            build=("${packages[@]}")
            leaf=vango/crates/vangod/src/main.rs
            hub=vango/crates/vango-cache/src/lib.rs
            bank=vango/crates/mono-bank
            ;;
    esac
}

# Usage: census <arm> <checkout> <rustflags>; lists every compile's mono items in $scratch/census-<arm>.
census() {
    rm -rf "$scratch/census-$1"
    mkdir -p "$scratch/census-$1"
    (cd "$scratch/$2" && MONO_UNITS=$scratch/census-$1 MONO_LIST=1 RUSTC_WRAPPER=$bench/mono-rustc.sh RUSTFLAGS=$3 \
        CARGO_INCREMENTAL=0 cargo test --no-run --locked -q --target-dir "$scratch/census-target" "${packages[@]}") \
        >"$scratch/census-$1.log" 2>&1 || { tail -40 "$scratch/census-$1.log" >&2 && die "census $1 failed"; }
    rm -rf "$scratch/census-target"
}

# Generates the bank in $scratch/bank, makes every workspace library and library-less binary in the build's
# graph load it (but those below), prunes the lines rustc rejects in that build and the test build, and records
# each loading member's normal dependency graph, without the bank, in $scratch/members.txt.
make_bank() {
    local dir=$scratch/bank package path round
    : >"$scratch/members.txt"
    cp -a "$scratch/default" "$dir"
    (cd "$dir" && cargo metadata --locked --format-version 1 --no-deps) | jq -r '.packages[].name' >"$scratch/workspace.txt"
    (cd "$dir" && cargo tree --locked -e normal --prefix none -f '{lib}|{p}|{f}' "${build[@]}") | sort -u >"$scratch/tree.txt"
    python3 -I "$bench/mono_bank.py" "$scratch/census-share" "$scratch/workspace.txt" "$scratch/tree.txt" "$dir/$bank" \
        >"$scratch/bank-candidates.txt"
    # A proc macro's tests resolve their dev-dependencies' features as the host's, where the bank pins only the
    # build's, so a member they use would compile the bank and its dependencies a second time; vango would load
    # the bank only into target compiles, so those members go without it.
    local skip
    skip=$(cd "$dir" && cargo metadata --locked --format-version 1 --no-deps | jq -c '[.packages[].name] as $ws
        | [.packages[] | select(any(.targets[]; .kind | index("proc-macro"))) | .dependencies[]
        | select(.kind == "dev" and (.name | IN($ws[]))) | .name]')
    while IFS='|' read -r _ package _; do
        read -r package _ path <<<"$package"
        [[ $path == "(/"* ]] || continue
        jq -e --arg p "$package" 'index($p) == null' <<<"$skip" >/dev/null || continue
        path=${path#(}
        path=${path%)}
        # By manifest, since a registry crate can share a member's name (moq's qmux).
        (cd "$scratch/default" && cargo tree --locked --offline -e normal --prefix none -f '{lib}' \
            --manifest-path "$scratch/default${path#"$dir"}/Cargo.toml") |
            sed -e 's/ (\*)$//' -e '/^$/d' -e "s/^/$package|/" >>"$scratch/members.txt"
        (cd "$dir" && cargo add -q --offline --path "$bank" -p "$package")
        # The library's root, else every binary's, since a binary-only package loads no library.
        (cd "$dir" && cargo metadata --offline --format-version 1 --no-deps) |
            jq -r --arg p "$package" '.packages[] | select(.name == $p) | .targets as $t
                | ([$t[] | select(.kind | index("lib"))] | if length > 0 then . else [$t[] | select(.kind | index("bin"))] end)
                | .[].src_path' |
            while read -r path; do
                printf '\nextern crate mono_bank as _;\n' >>"$path"
            done
    done < <(grep '|.*(/' "$scratch/tree.txt" | grep -v '(proc-macro)' | grep -v '(\*)')
    for round in $(seq 12); do
        # The tests' graph can enable features the build's does not, so the bank must compile in both.
        if (cd "$dir" && export CARGO_INCREMENTAL=0 &&
            cargo build --message-format=json -q --target-dir "$scratch/bank-target" "${build[@]}" &&
            cargo test --no-run --message-format=json -q --target-dir "$scratch/bank-target" "${packages[@]}") \
            >"$scratch/bank-messages.json" 2>"$scratch/bank-build.log"; then
            wc -l <"$dir/$bank/src/lib.rs" >>"$scratch/bank-candidates.txt"
            rm -rf "$scratch/bank-target"
            git -C "$dir" add -A
            git -C "$dir" -c user.name=bench -c user.email=bench@localhost commit -q -m mono-bank
            return
        fi
        echo "bank round $round dropped $(python3 -I "$bench/mono_bank.py" prune "$dir/$bank/src/lib.rs" "$scratch/bank-messages.json") lines"
    done
    die "the bank still fails to build; see $scratch/bank-build.log"
}

# Usage: row <arm> <scenario> <command>...; measures the command in $src and appends a report row with vango's
# action counts.
row() {
    local arm=$1 scenario=$2 summary
    shift 2
    measure "$arm $scenario" "$@" >/dev/null
    summary=$(grep -oE 'vango: [0-9]+ actions, [0-9]+ fresh, [0-9]+ from cache, [0-9]+ ran' "$scratch/$arm $scenario.log" | tail -1)
    # measure's row ends in `|`; add the action counts as a column.
    sed -i "\$ s/\$/ ${summary#vango: } |/" "$report"
    tail -1 "$report"
}

# Usage: arm <name> <checkout> <rustflags>; runs the arm's scenarios on fresh daemons and targets.
arm() {
    local name=$1 dir=$scratch/$2 flags=$3
    local vango=(env "CARGO_BUILD_RUSTFLAGS=$flags" "$release/vango")
    src=$dir
    git -C "$dir" checkout -q -- .
    # vango reads sources cargo has unpacked, and cargo unpacks only what it compiled.
    (cd "$dir" && cargo fetch --locked -q)
    rm -rf "$dir/target"
    start "$name-test"
    local socket=(--socket "$scratch/run/$name-test.sock")
    row "$name" test-build env CARGO_INCREMENTAL=0 "${vango[@]}" test --no-run "${packages[@]}" "${socket[@]}"
    "$bench/run.sh" edit "$dir/$hub"
    row "$name" test-edit env CARGO_INCREMENTAL=0 "${vango[@]}" test --no-run "${packages[@]}" "${socket[@]}"
    rm -rf "$dir/target"
    row "$name" test-restore env CARGO_INCREMENTAL=0 "${vango[@]}" test --no-run "${packages[@]}" "${socket[@]}"
    git -C "$dir" checkout -q -- .
    rm -rf "$dir/target"
    start "$name-build"
    socket=(--socket "$scratch/run/$name-build.sock")
    row "$name" build "${vango[@]}" build "${build[@]}" "${socket[@]}"
    "$bench/run.sh" edit "$dir/$leaf"
    row "$name" edit-leaf "${vango[@]}" build "${build[@]}" "${socket[@]}"
    "$bench/run.sh" edit "$dir/$hub"
    row "$name" edit-hub "${vango[@]}" build "${build[@]}" "${socket[@]}"
    git -C "$dir" checkout -q -- .
    rm -rf "$dir/target"
}

# Usage: items <arm>; the census's mono-item and instruction totals by kind of compile, as JSON lines.
items() {
    local unit
    for unit in "$scratch/census-$1"/*/unit.json; do
        jq -c --arg n "$(grep -c '^MONO_ITEM ' "${unit%/unit.json}/items" || true)" \
            --slurpfile ws <(jq -R . "$scratch/workspace.txt" | jq -s .) \
            '{kind: (if .crate == "build_script_build" or (.types | index("proc-macro")) then "host"
                elif .package == "mono-bank" then "bank"
                elif (.package | IN($ws[0][])) then (if .test then "workspace test" else "workspace" end)
                else "dependency" end), items: ($n | tonumber), instructions}' "$unit"
    done
}

run_corpus() {
    local name=$1
    scratch=/var/tmp/rust2-bench-$USER/mono-bank/$name
    report=$scratch/report.md
    daemons=()
    rm -rf "$scratch"
    # vangod refuses a socket directory others can write, whatever the umask.
    mkdir -p "$scratch"
    mkdir -m 700 "$scratch/run"
    corpus "$name" "$scratch/default"
    census share default ""
    census noshare default "-Zshare-generics=no"
    make_bank
    census bank bank ""
    {
        echo "# Generic sharing on $name, $(date -u +%F)"
        echo
        echo "Census (cargo test --no-run, mono-item listing on, so instructions run high):"
        echo
        echo "| arm | kind | compiles | mono items | instructions (G) |"
        echo "| --- | --- | ---: | ---: | ---: |"
        for census in share noshare bank; do
            items "$census" | jq -rs --arg arm "$census" 'group_by(.kind)[]
                | "| \($arm) | \(.[0].kind) | \(length) | \(map(.items) | add) | \(map(.instructions) | add / 1e9 | round) |"'
        done
        echo
        local counts
        mapfile -t counts < <(tr ' ' '\n' <"$scratch/bank-candidates.txt")
        # The bank's source opens with three lines of attributes and `extern crate alloc`.
        echo "Bank: ${counts[0]} candidate instances, ${counts[1]} nameable by path, $((counts[2] - 3)) kept."
        echo
        read -r deps members average single < <(python3 -I "$bench/mono_bank.py" blast "$scratch/bank/$bank/Cargo.toml" "$scratch/members.txt")
        echo "Lockfile: the bank depends on $deps crates, so a bump of any rebuilds all $members members loading it;" \
            "without it, a bump of one rebuilds $average of them on average, and 1 for $single of them."
        echo
        echo "| run | instructions (G) | CPU-s | daemon CPU-s | wall s | actions |"
        echo "| --- | ---: | ---: | ---: | ---: | --- |"
    } >"$report"
    arm share default ""
    arm noshare default "-Zshare-generics=no"
    arm bank bank ""
    arm share-control default ""
    for pid in "${daemons[@]}"; do
        kill "$pid" 2>/dev/null || true
    done
    wait 2>/dev/null || true
    daemons=()
}

trap 'for pid in "${daemons[@]}"; do kill "$pid" 2>/dev/null || true; done' EXIT
for name in "${corpora[@]}"; do
    run_corpus "$name"
done
