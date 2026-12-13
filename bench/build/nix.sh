#!/usr/bin/env bash
# Measures moq's Nix release builds (nix/crates.nix's crate2nix) against cargo
# through mbx, in retired instructions. Usage and output are in README.md.
set -euo pipefail

bench=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$bench/../.." && pwd)

# The build-bench shell carries hyperfine, taplo, and jq.
if [[ -z ${RUST2_BENCH_NIGHTLY:-} ]]; then
    exec nix develop "$root#build-bench" --command "$bench/nix.sh" "$@"
fi

die() {
    echo "bench-nix: $*" >&2
    exit 1
}

usage() {
    cat <<'EOF'
Usage: just bench-nix [OPTIONS]

Options:
  --variant NAME   Measure only this variant (repeatable): crate2nix or
                   cargo-mbx (default: both)
  --out DIR        Write results to this new or empty directory
                   (default: target/bench/nix/<UTC time>)
  --patch FILE     Apply this `git apply` patch to moq at the pin, to measure
                   a change before nix.toml can pin it (absolute, or relative
                   to the repository root)
EOF
}

all_variants=(crate2nix cargo-mbx)
variants=()
out=
patch=
while (($#)); do
    case $1 in
        --variant) variants+=("${2:?--variant needs a name}") && shift 2 ;;
        --out) out=${2:?--out needs a directory} && shift 2 ;;
        --patch)
            patch=$(realpath -e "${2:?--patch needs a file}") || die "no patch at $2"
            shift 2
            ;;
        -h | --help) usage && exit 0 ;;
        *) usage >&2 && die "unknown argument: $1" ;;
    esac
done
((${#variants[@]})) || variants=("${all_variants[@]}")
for name in "${variants[@]}"; do
    [[ " ${all_variants[*]} " == *" $name "* ]] || die "unknown variant: $name"
done

config=$(taplo get -f "$bench/nix.toml" -o json)
field() { jq -r "$1" <<<"$config"; }
mapfile -t packages < <(field '.packages[]')
mapfile -t bump < <(field '.bump[]')
hub=$(field .hub)

# Apart from run.sh's, so a `just bench` beside this run keeps its checkout.
work=/var/tmp/rust2-bench-$(id -un)/nix
results=$root/target/bench/nix
out=${out:-$results/$(date -u +%Y%m%dT%H%M%SZ)}
[[ -z $(find "$out" -mindepth 1 -print -quit 2>/dev/null) ]] || die "$out is not empty; pass a new --out"
mkdir -p "$work" "$out/raw" "$out/logs"
out=$(cd "$out" && pwd)
src=$work/src

# As in run.sh: none of the caller's cargo, rustc, or mbx settings reach the builds.
caller_vars=("${!CARGO@}" "${!RUSTC@}" "${!RUSTDOC@}" "${!RUSTUP@}" "${!MBX@}")
for name in RUSTFLAGS CI TF_BUILD; do
    [[ -z ${!name+set} ]] || caller_vars+=("$name")
done
if ((${#caller_vars[@]})); then
    echo "bench-nix: ignoring ${caller_vars[*]}"
    unset "${caller_vars[@]}"
fi
export CARGO_HOME=$work/cargo-home

record_host() {
    jq -n \
        --arg date "$(date -u +%FT%TZ)" \
        --arg os "$(uname -srm)" \
        --arg cpu "$(sed -n 's/^model name[[:space:]]*: //p' /proc/cpuinfo | head -1)" \
        --arg cpus "$(getconf _NPROCESSORS_ONLN)" \
        --arg memory "$(awk '/MemTotal/ { printf "%.0f GiB", $2 / 1048576 }' /proc/meminfo)" \
        --arg rust2 "$(git -C "$root" rev-parse HEAD)" \
        --arg moq "$(field .rev)" \
        --arg patch "${patch:+$(basename "$patch") $(sha256sum "$patch" | cut -c1-12)}" \
        --arg nix "$(nix --version)" \
        --arg rustc "$("$toolchain/bin/rustc" -V)" \
        --arg mbx "$("$mbx/bin/mbx" --version)" \
        --arg crate2nix "$("$generator/bin/crate2nix" --version)" \
        '$ARGS.named' >"$out/host.json"
}

# Resets the checkout to the pin and --patch, with no edit and the pinned lockfile.
checkout() {
    local rev
    rev=$(field .rev)
    if [[ ! -d $src/.git ]]; then
        git init -q "$src"
        git -C "$src" remote add origin "$(field .git)"
    fi
    if [[ $(git -C "$src" rev-parse -q --verify HEAD || true) != "$rev" ]]; then
        git -C "$src" fetch -q --depth 1 origin "$rev"
        git -C "$src" checkout -q -f --detach FETCH_HEAD
    fi
    git -C "$src" reset -q --hard "$rev"
    git -C "$src" clean -qfdx
    # Staged, so restoring the hub and judging the lockfile both start from it.
    [[ -z $patch ]] || git -C "$src" apply --index "$patch" || die "--patch does not apply at moq $rev"
}

# Times one command with hyperfine, its output in the log. hyperfine runs a
# command without a shell, so one redirects it.
time_cmd() { # json log command...
    local json=$1 log=$2 cmd
    shift 2
    cmd="$(printf '%q ' "$@") >$(printf '%q' "$log") 2>&1"
    hyperfine --style none --runs 1 --export-json "$json" "bash -c $(printf '%q' "$cmd")" >/dev/null ||
        { tail -60 "$log" >&2 && die "failed: $*"; }
}

# One hyperfine measurement, as the results record it.
measurement() { # hyperfine.json
    jq -c '.results[0].measurements[0]
        | {wall: .time_wall_clock.value, cpu: .time_cpu.value, instructions: .instructions.value, rss: .memory_peak_resident.value}' "$1"
}

# Appends one step's result. `compiled` counts the compilations that ran the
# compiler and `restored` those a cache served, each as the variant can tell.
record() { # variant scenario package compiled restored eval build
    jq -n -c --arg variant "$1" --arg scenario "$2" --arg package "$3" \
        --argjson compiled "$4" --argjson restored "$5" --argjson eval "$6" --argjson build "$7" \
        '{$variant, $scenario, $package, $eval, $build, $compiled, $restored}' >>"$out/results.jsonl"
}

# The crate2nix variant builds in a store of its own, so it starts from nothing
# and substitutes only what cache.nixos.org serves, never nix.moq.dev's crates.
# Builds run as this user, so their CPU time is this process's children's, in a
# build directory of the store's own, since the host's may belong to its daemon.
nixo=(--store "$work/crate2nix/store" --option build-dir "$work/crate2nix/build"
    --option substituters https://cache.nixos.org --option max-jobs "$(getconf _NPROCESSORS_ONLN)" --option cores 0)

# One crate2nix step: evaluate, realise what the build needs but does not
# measure (toolchain, sources, C libraries), then time the build. `compiled`
# counts the crate derivations it ran, which reuse every earlier one unchanged.
nix_step() { # scenario package
    local scenario=$1 package=$2 drv tag=crate2nix.$1
    local -a crates prereqs built
    time_cmd "$out/raw/$tag.eval.json" "$out/logs/$tag.eval.log" \
        nix "${nixo[@]}" eval --raw "${eval_args[@]}" "crate2nix.$package.drvPath"
    # The log also holds nix's warnings; the path is its last store derivation.
    drv=$(grep -o '/nix/store/[^ ]*\.drv' "$out/logs/$tag.eval.log" | tail -1 || true)
    [[ $drv == /nix/store/*.drv ]] || die "crate2nix $scenario evaluated to $drv"
    nix "${nixo[@]}" derivation show -r "$drv" >"$work/closure.json"
    mapfile -t crates < <(jq -r '.derivations // . | to_entries[] | select(.value.env.crateName != null) | .key' "$work/closure.json")
    ((${#crates[@]})) || die "crate2nix $scenario has no crate derivations; did \`nix derivation show\` change shape?"
    mapfile -t prereqs < <(jq -r --args '
        (.derivations // .) as $d
        | [$ARGS.positional[] | $d[.].inputs.drvs // $d[.].inputDrvs | to_entries[]
            | select(.key | IN($ARGS.positional[]) | not)
            | "/nix/store/\(.key | ltrimstr("/nix/store/"))^\(.value.outputs // .value | join(","))"]
        | unique[]' "${crates[@]}" <"$work/closure.json")
    # Every crate takes at least stdenv and the toolchain.
    ((${#prereqs[@]})) || die "crate2nix $scenario found no prerequisites; did \`nix derivation show\` change shape?"
    nix "${nixo[@]}" build --no-link "${prereqs[@]}" >"$out/logs/$tag.prereqs.log" 2>&1 ||
        { tail -40 "$out/logs/$tag.prereqs.log" >&2 && die "crate2nix failed to realise what $scenario needs"; }
    mapfile -t built < <(nix "${nixo[@]}" build --dry-run "$drv^out" 2>&1 |
        sed -n 's|^  \(/nix/store/\)\?\(.*\.drv\)$|\2|p' | grep -Fx -f <(printf '%s\n' "${crates[@]##*/}") || true)
    time_cmd "$out/raw/$tag.build.json" "$out/logs/$tag.build.log" nix "${nixo[@]}" build --no-link -L "$drv^out"
    record crate2nix "$scenario" "$package" "${#built[@]}" null \
        "$(measurement "$out/raw/$tag.eval.json")" "$(measurement "$out/raw/$tag.build.json")"
}

# One step of cargo with mbx: a fresh target directory, as a CI job starts with,
# on the private store earlier steps filled.
cargo_step() { # scenario package
    local scenario=$1 package=$2 tag=cargo-mbx.$1 compiled restored
    rm -rf "$CARGO_TARGET_DIR" "$MBX_STATS_REPORT"
    (
        cd "$src"
        time_cmd "$out/raw/$tag.build.json" "$out/logs/$tag.build.log" \
            "$mbx/bin/mbx" build --release --locked --offline -p "$package" --features "$(jq -r --arg p "$package" '.[$p] | join(",")' <<<"$features")"
    )
    [[ -s $MBX_STATS_REPORT ]] || die "mbx wrote no stats report to $MBX_STATS_REPORT"
    read -r compiled restored < <(jq -r '"\(.misses + .unconsulted) \(.hits)"' "$MBX_STATS_REPORT")
    record cargo-mbx "$scenario" "$package" "$compiled" "$restored" null "$(measurement "$out/raw/$tag.build.json")"
}

# Regenerates rs/Cargo.nix as `just rs cargo-nix` does, but for nixfmt, which
# changes no build. A project commits it, so its time is recorded apart.
generate() {
    local lock tag
    git -C "$src" diff --quiet -- Cargo.lock && lock=pinned || lock=bumped
    tag=crate2nix.generate-$lock
    (cd "$src" && PATH=$toolchain/bin:$PATH time_cmd "$out/raw/$tag.json" "$out/logs/$tag.log" \
        "$generator/bin/crate2nix" generate -f Cargo.toml -o rs/Cargo.nix -h rs/crate-hashes.json)
    measurement "$out/raw/$tag.json" | jq -c --arg lock "$lock" '{$lock} + .' >>"$out/generate.jsonl"
}

# Runs every scenario for one variant, from an empty store.
run_variant() { # variant
    local variant=$1 first=${packages[0]} second=${packages[1]}
    echo "bench-nix: $variant"
    [[ ! -e $work/$variant ]] || chmod -R u+w "$work/$variant"
    rm -rf "${work:?}/$variant"
    mkdir -p "$work/$variant"
    checkout
    if [[ $variant == cargo-mbx ]]; then
        step() { cargo_step "$1" "$2"; }
        # A config of its own, so the host's remote cache and shared directories
        # stay out, and no incremental state, as on a CI runner.
        mkdir -p "$work/$variant/config/mbx"
        printf '%s\n' 'incremental = false' 'learned_incremental = false' 'shared_incremental = false' \
            >"$work/$variant/config/mbx/config.toml"
        # The toolchain, features, and flags of the Nix builds, set as a CI job would.
        export XDG_CONFIG_HOME=$work/$variant/config MBX_CACHE_DIR=$work/$variant/mbx MBX_GC_AUTO=0 \
            MBX_STATS_REPORT=$work/$variant/report.json CARGO_TARGET_DIR=$work/$variant/target \
            PATH=$toolchain/bin:$PATH RUSTFLAGS=$rustflags CI=true
        (cd "$src" && cargo fetch --locked -q)
    else
        mkdir -p "$work/$variant/build"
        step() { nix_step "$1" "$2"; }
    fi
    [[ $variant != crate2nix ]] || generate
    step clean "$first"
    step second-package "$second"
    "$bench/run.sh" edit "$src/$hub"
    step edit-hub "$first"
    git -C "$src" checkout -q -- "$hub"
    (cd "$src" && PATH=$toolchain/bin:$PATH cargo update -q "${bump[@]}")
    [[ $variant != crate2nix ]] || generate
    [[ $variant != cargo-mbx ]] || (cd "$src" && cargo fetch --locked -q)
    step lock-bump "$first"
    # A store holds gigabytes.
    chmod -R u+w "$work/$variant"
    rm -rf "${work:?}/$variant"
}

checkout
eval_args=(--impure -f "$bench/nix.nix" --argstr src "$src")
tool() { nix build --no-link --print-out-paths "${eval_args[@]}" "$1"; }
toolchain=$(tool toolchain)
mbx=$(tool mbx)
generator=$(tool generator)
features=$(nix eval --json "${eval_args[@]}" packages)
rustflags=$(nix eval --raw "${eval_args[@]}" rustflags --apply toString)
record_host
for variant in "${variants[@]}"; do
    # A subshell keeps one variant's environment out of the next.
    (run_variant "$variant")
done
jq -n -r -f "$bench/nix-report.jq" --slurpfile host "$out/host.json" --slurpfile results "$out/results.jsonl" \
    --slurpfile generate <(cat "$out/generate.jsonl" 2>/dev/null) >"$out/report.md"
mkdir -p "$results"
ln -sfn "$out" "$results/latest"
echo "bench-nix: report at $out/report.md"
