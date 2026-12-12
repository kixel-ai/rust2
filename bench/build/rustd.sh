#!/usr/bin/env bash
# Reruns the rustd spike's measurements (README.md, "rustd"), keeping every file rustd,
# its toolchain, its store, and the checkouts write under .tmp/rustd-bench, and the
# daemon's socket under XDG_RUNTIME_DIR, since a socket path inside a worktree is longer
# than the 108 bytes Linux allows.
#
# Usage: bench/build/rustd.sh setup
#        bench/build/rustd.sh kla|moq-relay|moq-net|ir|release cargo|rustd
#
# Each run prints one JSON line per build: its wall time, the CPU time of the command
# and what it waited for, and the CPU time the rustd daemon and its workers spent over
# it. Run it under `quest gate`, which kills what the command leaves running: one
# invocation is one daemon lifetime, so a warm edit is warm only within one.
set -euo pipefail
# EPOCHREALTIME's decimal point is the locale's; measure reads it as `.`.
export LC_ALL=C

# Physical paths, since daemon_ticks matches them against /proc/<pid>/exe.
bench=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)
root=$(cd "$bench/../.." && pwd -P)
T=$root/.tmp/rustd-bench
# The nightly release measured, published 2026-10-21 from rustd main ebcd234. The tag
# moves, so a different archive fails the checksum rather than measuring another build;
# then build ebcd234 from source as its README says and put its four binaries in $bin.
sha=23d80371b38cddee271fa19f5ebd2f401634aef97fa8d5e8b996ca24652d96bb
bin=$T/rustd-x86_64-unknown-linux-gnu

die() {
    echo "rustd.sh: $*" >&2
    exit 1
}

setup() {
    mkdir -p "$T"
    cd "$T"
    if [[ ! -x $bin/rustd ]]; then
        gh release download nightly -R DioxusLabs/rustd -p rustd-x86_64-unknown-linux-gnu.tar.gz --clobber
        echo "$sha  rustd-x86_64-unknown-linux-gnu.tar.gz" | sha256sum -c - ||
            die "the nightly release moved past ebcd234: build that commit from source into $bin"
        tar -xzf rustd-x86_64-unknown-linux-gnu.tar.gz
    fi
    # rustd links against what rustc 1.99.0 builds, and needs its rust-src.
    local overlay nixpkgs
    overlay=$(jq -r '.nodes["rust-overlay"].locked.rev' "$root/flake.lock")
    nixpkgs=$(jq -r '.nodes.nixpkgs.locked | "\(.owner)/\(.repo)/\(.rev)"' "$root/flake.lock")
    nix build --impure -o rust-1.99 --expr "
      let pkgs = import (builtins.getFlake \"github:$nixpkgs\") {
        system = \"x86_64-linux\";
        overlays = [ (import (builtins.getFlake \"github:oxalica/rust-overlay/$overlay\")) ];
      };
      in pkgs.rust-bin.stable.\"1.99.0\".default.override { extensions = [ \"rust-src\" ]; }"
    # Each corpus is a repository of its own, so rustd keys its database by it alone.
    local rev
    rev=$(awk -F'"' '/^rev = / { print $2; exit }' "$bench/corpus.toml")
    [[ -d moq ]] || git clone -q https://github.com/moq-dev/moq moq
    git -C moq checkout -q "$rev"
    local kla_rev=ef5c656fd5d981383dae04b554099c0f3459c422
    rm -rf kla-b
    [[ -d kla ]] || git clone -q https://github.com/kixel-ai/kla kla
    git -C kla worktree prune
    git -C kla checkout -q --force "$kla_rev"
    rm -f kla/rust-toolchain.toml
    repo release release
    repo ir ffi/ir
    # rust2-ir is a member of the nightly workspace, whose drivers link rustc's internals:
    # alone, on its own lockfile's versions.
    cp "$root/Cargo.lock" ir/
    printf '\n[workspace]\nresolver = "3"\n\n[workspace.lints.clippy]\nallow_attributes_without_reason = "warn"\n' >>ir/Cargo.toml
    commit ir
    # The second worktree, for rustd's cross-worktree reuse.
    git -C kla worktree add -q "$T/kla-b"
}

# The committed files of a directory of this repository, as a repository of its own.
repo() {
    rm -rf "${1:?}"
    mkdir "$1"
    git -C "$root" archive "HEAD:$2" | tar -x -C "$1"
    rm -f "$1/rust-toolchain.toml"
    git -C "$1" init -q
    printf 'target*\n' >"$1/.git/info/exclude"
    commit "$1"
}

commit() {
    git -C "$1" add -A
    git -C "$1" -c user.email=bench@localhost -c user.name=bench commit -qm "$1"
}

env_for() {
    export PATH=$bin:$T/rust-1.99/bin:$PATH
    export RUSTD_HOME=${XDG_RUNTIME_DIR:?}/rustd-bench RUSTD_CACHE=$T/store CARGO_HOME=$T/cargo-home
    unset RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER CARGO_BUILD_RUSTC_WRAPPER CARGO_TARGET_DIR RUSTFLAGS CI
    mkdir -p "$RUSTD_HOME" "$RUSTD_CACHE" "$CARGO_HOME"
}

# Clock ticks of every live process run from rustd's directory: a worker that exits
# within a build is missed, so the daemon's CPU is a lower bound.
daemon_ticks() {
    local total=0 pid exe stat
    for pid in /proc/[0-9]*; do
        exe=$(readlink "$pid/exe" 2>/dev/null) || continue
        [[ $exe == "$bin"/* ]] || continue
        stat=$(<"$pid/stat") || continue
        read -ra f <<<"${stat##*) }"
        total=$((total + f[11] + f[12] + f[13] + f[14]))
    done
    echo "$total"
}

# The CPU ticks of the children the script has waited for (`$$`, not a subshell's).
child_ticks() {
    local stat
    stat=$(<"/proc/$$/stat")
    read -ra f <<<"${stat##*) }"
    echo $((f[13] + f[14]))
}

# Runs a command and prints its measurement; its output goes to $T/<label>.log.
measure() {
    local label=$1 hz d0 c0 t0 code=0 wall
    shift
    hz=$(getconf CLK_TCK)
    d0=$(daemon_ticks) c0=$(child_ticks) t0=${EPOCHREALTIME/./}
    "$@" >"$T/$label.log" 2>&1 || code=$?
    wall=$((${EPOCHREALTIME/./} - t0))
    printf '{"label": "%s", "exit": %d, "wall": %d.%02d, "cpu": %s, "daemon_cpu": %s}\n' \
        "$label" "$code" $((wall / 1000000)) $((wall % 1000000 / 10000)) \
        "$(awk -v t=$(($(child_ticks) - c0)) -v hz="$hz" 'BEGIN { printf "%.2f", t / hz }')" \
        "$(awk -v t=$(($(daemon_ticks) - d0)) -v hz="$hz" 'BEGIN { printf "%.2f", t / hz }')"
}

# Every test's verdict, sorted, for the cargo and rustd lists to compare: verdicts NAME CMD...
verdicts() {
    local name=$1
    shift
    "$@" --no-fail-fast 2>&1 | grep -E '^test .* \.\.\. ' | sed 's/ (cached)//' | sort >"$T/$name.verdicts" || true
}

# A statement after LINE in FILE that changes with N: a body edit that reaches codegen.
mark() {
    awk -v line="$2" -v n="$3" '{ print; t = $0; sub(/^[ \t]+/, "", t) }
        t == line { found++; print "std::hint::black_box(" n "u64);" }
        END { exit found != 1 }' "$1" >"$1.new" || {
        rm -f "$1.new"
        die "$1 has no single line \`$2\`"
    }
    mv "$1.new" "$1"
}

# A cold test run, a no-change run, and three body edits LINE in FILE that a test reaches.
edits() {
    local dir=$1 file=$2 line=$3 i
    cd "$T/$dir"
    git checkout -q -- .
    measure "$label-cold" "${run[@]}"
    measure "$label-nochange" "${run[@]}"
    for i in 1 2 3; do
        git checkout -q -- .
        mark "$file" "$line" "$i"
        measure "$label-edit$i" "${run[@]}"
    done
    verdicts "$label" "${run[@]}"
    git checkout -q -- .
}

# moq's body edits from corpus.toml, through run.sh's marker that prints.
moq_edit() { RUST2_BENCH_NIGHTLY=unused "$bench/run.sh" edit "$@"; }

[[ ${1:-} == setup ]] && {
    setup
    exit 0
}
corpus=${1:-} tool=${2:-}
[[ $tool == cargo || $tool == rustd ]] || die "usage: rustd.sh setup | CORPUS cargo|rustd"
env_for
label=$corpus-$tool
if [[ $tool == cargo ]]; then
    # Cargo still reads every .cargo/config.toml above .tmp, the user's included, so a
    # `build.incremental = false` there would make the warm baseline cold. Only this arm:
    # rustd keys its builds by the variable. Any `[profile]` there applies to both arms.
    export CARGO_INCREMENTAL=1
    run=(cargo test --target-dir target-cargo)
else
    run=(cargo rustd test)
fi
case $corpus in
    kla)
        edits kla src/lib.rs 'pub fn max_states(mut self, n: usize) -> Self {'
        if [[ $tool == rustd ]]; then
            # The second worktree's first build, then an edit in it.
            cd "$T/kla-b"
            git checkout -q -- .
            measure "$label-wt2-first" "${run[@]}"
            mark src/lib.rs 'pub fn max_states(mut self, n: usize) -> Self {' 4
            measure "$label-wt2-edit" "${run[@]}"
            git checkout -q -- .
        fi
        ;;
    ir) edits ir src/doc.rs 'pub fn plain(note: &str) -> String {' ;;
    release) edits release src/main.rs 'fn run(args: Vec<String>) -> Result<()> {' ;;
    moq-net)
        # The hub marker no test reaches, then the async body edit the async tests run.
        run+=(-p moq-net --lib)
        cd "$T/moq"
        git checkout -q -- rs
        measure "$label-cold" "${run[@]}"
        for i in 1 2 3; do
            moq_edit rs/moq-net/src/lib.rs
            measure "$label-hub$i" "${run[@]}"
        done
        git checkout -q -- rs
        verdicts "$label" "${run[@]}"
        run+=(--features async)
        measure "$label-async-cold" "${run[@]}"
        for i in 1 2 3; do
            moq_edit rs/moq-net/src/session.rs 'pub async fn closed(&self) -> Error {'
            measure "$label-async$i" "${run[@]}" -- --nocapture
            # Each of the edit's own markers the tests printed.
            grep -c "rust2 bench edit $(sed -n 's/.*"rust2 bench edit \([0-9]*\)".*/\1/p' rs/moq-net/src/session.rs)" \
                "$T/$label-async$i.log" || true
        done
        git checkout -q -- rs
        verdicts "$label-async" "${run[@]}"
        ;;
    moq-relay)
        if [[ $tool == cargo ]]; then
            target=$T/moq/target-cargo build=(cargo build -p moq-relay --target-dir "$target")
        else
            target=$T/moq/target build=(cargo rustd build -p moq-relay)
        fi
        cd "$T/moq"
        git checkout -q -- rs
        measure "$label-cold" "${build[@]}"
        for i in 1 2 3; do
            moq_edit rs/moq-net/src/lib.rs
            measure "$label-hub$i" "${build[@]}"
        done
        git checkout -q -- rs
        for i in 1 2 3; do
            moq_edit rs/moq-net/src/goaway.rs 'pub fn send(self, goaway: Goaway) -> Result<()> {'
            measure "$label-sync$i" "${build[@]}"
            "$bench/moq-relay.sh" "$target" rs/moq-net/src/goaway.rs "$T/$label-sync$i.json" && cat "$T/$label-sync$i.json"
        done
        git checkout -q -- rs
        for i in 1 2 3; do
            moq_edit rs/moq-net/src/session.rs 'pub async fn closed(&self) -> Error {'
            measure "$label-async$i" "${build[@]}"
            "$bench/moq-relay.sh" "$target" rs/moq-net/src/session.rs "$T/$label-async$i.json" && cat "$T/$label-async$i.json"
        done
        git checkout -q -- rs
        ;;
    *) die "no corpus $corpus" ;;
esac
if [[ $tool == rustd ]]; then
    cargo rustd status
    rustd cache stats
    rustd stop
fi
