#!/usr/bin/env bash
# Measures moq-relay's proc-macro subtree (proc-macro crates and what only they use) in retired
# instructions: each compile under cargo, then vango cold on an empty daemon, a wiped target restored by a
# peer daemon through the first one's hub (another host of the same triple), and the same with another
# directory first on PATH (another checkout's dev shell). Then it totals the subtree work each moq
# Cargo.lock change since SINCE reruns. VANGO-REV builds vango at another revision for a before-and-after.
# Usage: proc-macros.sh [SINCE [VANGO-REV]] (default: 6 months ago, this checkout).
# The report lands in .tmp/proc-macro-bench/report.md. It enters the build-bench shell itself.
set -euo pipefail

bench=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$bench/../.." && pwd)
if [[ -z ${RUST2_BENCH_NIGHTLY:-} ]]; then
    exec nix develop "$root#build-bench" --command "$bench/proc-macros.sh" "$@"
fi
# shellcheck source=bench/build/vango-lib.sh
source "$bench/vango-lib.sh"
since=${1:-6 months ago}
rev=${2:-}

while IFS= read -r name; do
    unset "$name"
done < <(env | grep -oE '^(CARGO|RUSTC|RUSTDOC|RUSTFLAGS|MBX)[^=]*' || true)

scratch=$root/.tmp/proc-macro-bench
src=$scratch/src
report=$scratch/report.md
daemons=()
rm -rf "$scratch"
mkdir -p "$scratch/units" "$scratch/worktree-bin"
mkdir -m 700 "$scratch/run"
trap 'for pid in "${daemons[@]}"; do kill "$pid" 2>/dev/null || true; done' EXIT

vango_root=$root
if [[ -n $rev ]]; then
    vango_root=$scratch/vango-src
    git -C "$root" worktree add -q --detach "$vango_root" "$rev"
    trap 'for pid in "${daemons[@]}"; do kill "$pid" 2>/dev/null || true; done; git -C "$root" worktree remove --force "$vango_root"' EXIT
fi
cargo build --manifest-path "$vango_root/Cargo.toml" --release --locked -q -p vango -p vangod
release=$(cargo metadata --manifest-path "$vango_root/Cargo.toml" --format-version 1 --no-deps | jq -r .target_directory)/release
ticks=$(getconf CLK_TCK)

spec=$(moq_spec)
checkout_moq "$spec" "$src"
# The benchmark's cached clone may be shallow, which would cut the lockfile history short.
unshallow=()
[[ $(git -C "$src" rev-parse --is-shallow-repository) == false ]] || unshallow=(--unshallow)
git -C "$src" fetch -q "${unshallow[@]}" "$(jq -r .git <<<"$spec")" main:refs/remotes/origin/main
mapfile -t args < <(jq -r '.args[]' <<<"$spec")

(cd "$src" && CARGO_TARGET_DIR=$scratch/cargo-target RUSTC_WRAPPER=$bench/perf-rustc.sh \
    PROC_MACRO_UNITS=$scratch/units cargo build --locked -q "${args[@]}")

token=$(od -An -tx1 -N32 /dev/urandom | tr -d ' \n')
(
    umask 077
    printf '%s' "$token" >"$scratch/token"
    printf '{"%s": {"read": ["local"], "write": ["local"]}}' "$(printf '%s' "$token" | b3sum --no-names)" \
        >"$scratch/tokens.json"
)
start a --hub 127.0.0.1:0 --hub-tokens "$scratch/tokens.json"
hub=(--remote "http://$(cat "$scratch/a.hub")" --remote-token "$scratch/token")
start b "${hub[@]}"
start c "${hub[@]}"

{
    echo "# moq-relay's proc-macro subtree, $(date -u +%F), vango at $(git -C "$vango_root" rev-parse --short HEAD)"
    echo
    python3 -I "$bench/proc_macros.py" "$scratch/units" "$src" "$since"
    echo
    echo "| vango run | instructions (G) | CPU-s | daemon CPU-s | wall s |"
    echo "| --- | ---: | ---: | ---: | ---: |"
} >"$report"
vango=("$release/vango" build -v "${args[@]}")
measure "cold" "${vango[@]}" --socket "$scratch/run/a.sock"
rm -rf "$src/target/vango"
measure "same triple, peer over hub" "${vango[@]}" --socket "$scratch/run/b.sock"
rm -rf "$src/target/vango"
measure "same triple, peer over hub, another PATH" \
    env PATH="$scratch/worktree-bin:$PATH" "${vango[@]}" --socket "$scratch/run/c.sock"
echo >>"$report"
echo "Cold, vango ran $(grep -c '^ *Ran ' "$scratch/cold.log" || true) actions." >>"$report"
for label in "same triple, peer over hub" "same triple, peer over hub, another PATH"; do
    {
        echo
        echo "$label, vango ran $(grep -c '^ *Ran ' "$scratch/$label.log" || true) actions:"
        echo
        grep '^ *Ran ' "$scratch/$label.log" | sed 's/^ */- /' || true
    } >>"$report"
done
cat "$report"
