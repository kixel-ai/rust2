#!/usr/bin/env bash
# Measure release ThinLTO strategies for the pinned moq-relay corpus.
# Usage: thinlto.sh [--runs N] [--output FILE]
set -euo pipefail
export LC_ALL=C
die() {
    echo "thinlto: $*" >&2
    exit 1
}
bench=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$bench/../.." && pwd)
runs=1 output=
while (($#)); do
    case $1 in
        --runs)
            runs=$2
            shift 2
            ;;
        --output)
            output=$2
            shift 2
            ;;
        *) die "usage: $0 [--runs N] [--output FILE]" ;;
    esac
done
[[ $runs == 1 ]] || die "--runs must be 1 (each run needs a fresh target and edit)"
host=$(rustc -vV | sed -n 's/^host: //p')
jobs=${JOBS:-$(nproc)}
srcbase=$(mktemp -d "${TMPDIR:-/var/tmp}/rust2-thinlto.XXXXXXXX")
trap 'rm -rf "$srcbase"' EXIT
export LLD
LLD="$(rustc --print target-libdir)/../bin/gcc-ld/ld.lld"
[[ -x $LLD ]] || die "workspace toolchain has no gcc-ld/ld.lld"
# Time the actual linker, excluding the compiler driver and host build scripts.
mkdir "$srcbase/bin"
cat >"$srcbase/bin/ld.lld" <<'PY'
#!/usr/bin/env python3
import os
import subprocess
import sys
import time

args = sys.argv[1:]
start = time.monotonic()
subprocess.run([os.environ["LLD"], *args], check=True)
elapsed = time.monotonic() - start
if "-o" in args and os.path.basename(args[args.index("-o") + 1]).startswith("moq_relay-"):
    with open(os.environ["LINK_TIME"], "x") as out:
        print(f"{elapsed:.3f}", file=out)
PY
chmod +x "$srcbase/bin/ld.lld"
spec=$(taplo get -f "$bench/corpus.toml" -o json | jq -ce '.corpus[] | select(.name == "moq")')
rev=$(taplo get -f "$root/moq.toml" build_rev)
file=$(jq -er '.sync[0]' <<<"$spec")
line=$(jq -er '.sync[1]' <<<"$spec")
src=$srcbase/moq
origin=$root/.work/moq/repo.git
[[ -d $origin ]] || origin=$(jq -er .git <<<"$spec")
git init -q "$src"
git -C "$src" fetch -q --no-tags --depth=1 "$origin" "$rev"
git -C "$src" checkout -q --detach "$rev"
cargo_args=(--target "$host" --jobs "$jobs" --release --locked -p moq-relay)
(cd "$src" && cargo fetch --locked --target "$host")
[[ -n $output ]] || output=$root/target/bench/results/thinlto-$(date -u +%Y%m%dT%H%M%SZ).md
mkdir -p "$(dirname "$output")"
report=$srcbase/report.md
printf '# Cached linker ThinLTO measurement\n\n%s, %s jobs, %s, %s, moq %s\n\n' \
    "$host" "$jobs" "$(rustc -V)" "$("$LLD" --version)" "$rev" >"$report"
printf '| arm | build | wall (s) | CPU (s) | instructions | ld.lld (s) | stripped bytes | relay startup to marker (s) |\n|---|---|---:|---:|---:|---:|---:|---:|\n' >>"$report"
measure() {
    local stage=$1 prefix=$srcbase/$arm-$1 start end metrics
    export LINK_TIME=$prefix.link
    echo "$arm $stage" >&2
    start=$EPOCHREALTIME
    (cd "$src" && perf stat --no-scale -x, -e instructions,task-clock -o "$prefix.perf" \
        cargo build --offline "${cargo_args[@]}") >"$prefix.log" 2>&1 || {
        tail -80 "$prefix.log" >&2
        die "$arm $stage failed"
    }
    end=$EPOCHREALTIME
    [[ -s $LINK_TIME ]] || die "$arm $stage did not link moq-relay"
    metrics=$(awk -F, -v start="$start" -v end="$end" '
        $3 == "instructions" { i = $1 }
        $3 == "task-clock" && $2 == "msec" { c = $1 }
        END {
            if (!(i+0 > 0 && c+0 > 0)) exit 1
            printf "%.3f | %.3f | %s", end-start, c/1000, i
        }' "$prefix.perf") || {
        cat "$prefix.perf" >&2
        die "missing perf counters"
    }
    local binary=$CARGO_TARGET_DIR/$host/release/moq-relay runtime=-
    if [[ $stage != cold ]]; then
        "$bench/moq-relay.sh" "$CARGO_TARGET_DIR/$host" "$src/$file" "$prefix.json" release
        runtime=$(jq -er 'select(.result == "ok") | .seconds' "$prefix.json") ||
            {
                cat "$prefix.log" >&2
                die "missing or stale marker"
            }
    fi
    strip --strip-unneeded -o "$prefix.stripped" "$binary"
    printf '| %s | %s | %s | %s | %s | %s |\n' "$arm" "$stage" "$metrics" \
        "$(<"$LINK_TIME")" "$(stat -c %s "$prefix.stripped")" "$runtime" | tee -a "$report"
}
unset CARGO_ENCODED_RUSTFLAGS CARGO_PROFILE_RELEASE_CODEGEN_UNITS CARGO_PROFILE_RELEASE_DEBUG
export CARGO_INCREMENTAL=0
for arm in fat rustc-thin lld-thin-cached; do
    git -C "$src" restore -- "$file"
    export CARGO_TARGET_DIR=$srcbase/target-$arm
    export RUSTFLAGS="-C link-arg=-B$srcbase/bin/ -C link-arg=-fuse-ld=lld"
    case $arm in
        fat) unset CARGO_PROFILE_RELEASE_LTO ;;
        rustc-thin) export CARGO_PROFILE_RELEASE_LTO=thin ;;
        lld-thin-cached)
            export CARGO_PROFILE_RELEASE_LTO=off
            cache=$srcbase/cache
            mkdir "$cache"
            RUSTFLAGS+=" -C linker-plugin-lto -C link-arg=-Wl,--thinlto-cache-dir=$cache"
            RUSTFLAGS+=" -C link-arg=-Wl,--thinlto-cache-policy=cache_size_bytes=8g -C link-arg=-Wl,--thinlto-jobs=$jobs"
            ;;
    esac
    measure cold
    "$bench/edit.sh" "$src/$file" "$line"
    measure edit
done
# Same edited sources and cache, different absolute paths and empty Cargo target.
cp -a "$src" "$srcbase/moq-cross"
src=$srcbase/moq-cross
export CARGO_TARGET_DIR=$srcbase/target-cross
measure cross-worktree
cp "$report" "$output"
echo "$output"
