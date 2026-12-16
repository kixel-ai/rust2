#!/usr/bin/env bash
# Run in the build-bench shell with release builds of vango and vangod.
# Pass a local moq checkout containing build_rev and its history.
set -euo pipefail
bench=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$bench/../.." && pwd)
release="${CARGO_TARGET_DIR:-$root/target}/release"
# shellcheck source=bench/build/vango-lib.sh
source "$bench/vango-lib.sh"
mkdir -p "$root/.tmp"
scratch=$(mktemp -d "$root/.tmp/affected.XXXXXXXX")
echo "Logs and perf counters in $scratch"
# The shared target cache can evict an idle build during the history run.
# Vango re-execs itself for each sandboxed batch, so keep both tools alive.
mkdir "$scratch/bin"
cp "$release/vango" "$release/vangod" "$scratch/bin/"
release=$scratch/bin
git clone --quiet --shared --no-checkout "${1:?pass a local moq checkout}" "$scratch/moq"
cd "$scratch/moq"
rev=$(python3 -c 'import sys,tomllib; print(tomllib.load(open(sys.argv[1],"rb"))["build_rev"])' "$root/moq.toml")
git checkout -q --detach "$rev"
# Model the last fetch of main at the corpus pin, independently of today's tip.
git update-ref refs/remotes/origin/main "$rev"
export PATH="$release:$PATH"
while IFS= read -r name; do
    unset "$name"
done < <(env | grep -oE '^(CARGO|RUSTC|RUSTDOC|RUSTFLAGS|MBX)[^=]*' || true)
export CARGO_INCREMENTAL=1
cargo fetch --locked -q
init_daemons
start local
if [[ ${2:-} == --history ]]; then
    python3 "$bench/vango-affected.py" "$release/vango" "$sockets/local.sock"
    exit
fi
measure_case() {
    local label=$1
    shift
    perf stat --no-scale -e instructions:u -x , -o "$scratch/$label.perf" "$@" \
        >"$scratch/$label.out" 2>"$scratch/$label.err" || {
        tail -40 "$scratch/$label.err" >&2
        exit 1
    }
    local count
    count=$(counted "$label")
    echo "$label $count" | tee -a "$scratch/instructions"
    grep -E 'vango: affected:|Cached test verdict' "$scratch/$label.err" || :
}
for mode in core async; do
    args=(--socket "$sockets/local.sock" -p moq-net -v)
    if [[ $mode == async ]]; then args+=(-F async); fi
    test_cmd=(vango test "${args[@]}")
    measure_case "$mode-build" "${test_cmd[@]}" --no-run
    source=rs/moq-net/src/goaway.rs
    sed -i 's/let millis = timeout.as_nanos()/let millis = std::hint::black_box(timeout).as_nanos()/' "$source"
    git diff --quiet && die "missing sync edit"
    measure_case "$mode-miss" "${test_cmd[@]}" --affected
    measure_case "$mode-miss-replay" "${test_cmd[@]}" --affected
    measure_case "$mode-produce" "$root/vango/coverage-main.sh" "${args[@]}"
    measure_case "$mode-hit" "${test_cmd[@]}" --affected
    grep -q 'affected: selected' "$scratch/$mode-hit.err" || die "no coverage hit"
    measure_case "$mode-full" "${test_cmd[@]}"
    measure_case "$mode-replay" "${test_cmd[@]}"
    git restore "$source"
done
source=rs/moq-net/src/auth.rs
sed -i 's/let auth = self.present(token.into())?;/let auth = self.present(std::hint::black_box(token.into()))?;/' "$source"
git diff --quiet && die "missing async edit"
measure_case async-rebuild "${test_cmd[@]}" --no-run
measure_case async-fallback "${test_cmd[@]}" --affected
measure_case async-fallback-full "${test_cmd[@]}"
measure_case async-fallback-replay "${test_cmd[@]}"
git restore "$source"

# Positive replay control. moq-net's native build scripts can disable verdicts.
mkdir -p "$scratch/replay/src"
cd "$scratch/replay"
git init -q -b main
printf '[workspace]\n[package]\nname="replay"\nversion="0.1.0"\nedition="2024"\n[lib]\ndoctest=false\n' >Cargo.toml
printf 'fn value()->u32 { 1 }\n#[test] fn checks(){ assert!(value()>0) }\n#[test] fn control(){}\n' >src/lib.rs
echo /target/ >.gitignore
cargo generate-lockfile --offline
git add .
git -c user.name=bench -c user.email=bench@example.org -c commit.gpgsign=false commit -qm pristine
test_cmd=(vango test --socket "$sockets/local.sock" -v)
measure_case control-build "${test_cmd[@]}" --no-run
sed -i 's/{ 1 }/{ 2 }/' src/lib.rs
measure_case control-miss "${test_cmd[@]}" --affected
measure_case control-replay "${test_cmd[@]}" --affected
grep -q 'Cached test verdict' "$scratch/control-replay.err" || die "expected a replay on fallback"

# Estimate the ordinary splice overhead from the difference between misses.
awk '
    { cost[$1] = $2 }
    END {
        for (i = 1; i <= 2; i++) {
            mode = (i == 1 ? "core" : "async")
            affected += cost[mode "-produce"] + cost[mode "-miss"] + cost[mode "-miss-replay"] + cost[mode "-hit"]
            ordinary += cost[mode "-miss"] - cost[mode "-miss-replay"] + 3 * cost[mode "-replay"]
        }
        common = cost["async-rebuild"] + cost["control-miss"] + cost["control-replay"]
        printf "Affected %.2fG, estimated ordinary %.2fG\n", (affected + common + cost["async-fallback"]) / 1e9, (ordinary + common + cost["async-fallback-replay"]) / 1e9
    }
' "$scratch/instructions"
