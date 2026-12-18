#!/usr/bin/env bash
# Run inside the dev shell with quest gate. Compare the same release vango with and without
# its matching nightly driver, on two dedicated copies of the pinned edit-sync corpus.
set -euo pipefail

bench=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$bench/../.." && pwd)
# shellcheck source=bench/build/vango-lib.sh
source "$bench/vango-lib.sh"
scratch=$root/.tmp/vango-overlay
mkdir -p "$scratch"
spec=$(moq_spec)
mapfile -t edit < <(jq -r '.sync[]' <<<"$spec")
nightly=${RUST2_TOOLCHAIN:?run inside the dev shell}/bin
cargo build --locked --release -p vango
vango=$(cargo metadata --no-deps --format-version 1 | jq -r .target_directory)/release/vango
driver=$(
    cd "$root/nightly"
    build_path="${RUST2_CARGO_SHIM:+$RUST2_CARGO_SHIM:}$nightly:$PATH"
    PATH="$build_path" cargo build --locked --release -p vango-driver
    PATH="$build_path" cargo metadata --no-deps --format-version 1 | jq -r .target_directory
)/release
export PATH="$nightly:$PATH" CARGO_PROFILE_DEV_DEBUG=2 CARGO_INCREMENTAL=1
unset RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER RUSTC RUSTDOC CARGO_TARGET_DIR
if command -v vango-driver >/dev/null; then die "remove vango-driver from the control PATH"; fi

build() {
    local path=$PATH
    if [[ $1 == overlay ]]; then path="$driver:$path"; fi
    (cd "$scratch/$1" && PATH="$path" "$vango" build -v --no-cache -p moq-relay)
}

PATH="$driver:$PATH" "$bench/vango-overlay-test.sh" "$vango"

for arm in stock overlay; do
    src=$scratch/$arm
    if [[ ! -d $src ]]; then checkout_moq "$spec" "$src"; fi
    [[ $(git -C "$src" rev-parse HEAD) == "$(jq -r .rev <<<"$spec")" ]] || die "wrong corpus in $src"
    (cd "$src" && cargo fetch --locked -q)
    "$bench/edit.sh" "$src/${edit[0]}" "${edit[1]}"
    build "$arm" 2>"$scratch/$arm.warm.log"
    stat -c "$arm warm_bytes=%s" "$src/target/vango/debug/moq-relay"
done

for ((i = 1; i <= ${1:-5}; i++)); do
    for arm in stock overlay; do
        src=$scratch/$arm
        run=$scratch/$arm.$i
        "$bench/edit.sh" "$src/${edit[0]}" "${edit[1]}"
        start=$EPOCHREALTIME
        build "$arm" 2>"$run.build"
        end=$EPOCHREALTIME
        stat -c "$arm spliced_bytes=%s" "$src/target/vango/debug/moq-relay"
        "$bench/moq-relay.sh" "$src/target/vango" "$src/${edit[0]}" "$run.json"
        [[ $(jq -r .result "$run.json") == ok ]] || die "wrong marker in $run.log"
        if [[ $arm == overlay ]]; then
            grep -E 'Overlay .*goaway.rs:[0-9]+ send in ' "$run.build"
        else
            grep 'Recompiled moq_net in ' "$run.build"
        fi
        grep -E 'Spliced [0-9]+ into moq_relay-.*: [1-9][0-9]* functions redirected' "$run.build"
        jq -er '.actions[] | select(.invocation.args[1] == "moq_net" and .spliced) |
            "compiler_cpu_ms=\(.cpu_ns / 1e6)"' "$src/target/vango/.explain/build-dev.json"
        jq -r --argjson start "$start" --argjson end "$end" --arg arm "$arm" \
            '"\($arm) marker=ok total_ms=\((($end - $start + .seconds)*1000) | round)"' "$run.json"
    done
done

# Exercise the other pinned edit after timing so its full rebuild cannot affect the samples.
mapfile -t async < <(jq -r '.async[]' <<<"$spec")
src=$scratch/overlay
sed -i '/__rust2_bench_edit/d' "$src/${edit[0]}"
for phase in warm edit; do
    "$bench/edit.sh" "$src/${async[0]}" "${async[1]}"
    build overlay 2>"$scratch/async.$phase"
done
grep -E 'edited the function .closed.*async fn' "$scratch/async.edit"
"$bench/moq-relay.sh" "$src/target/vango" "$src/${async[0]}" "$scratch/async.json"
jq -e '.result == "ok"' "$scratch/async.json"
sed -i '/__rust2_bench_edit/d' "$src/${async[0]}"

# At rustd.sh's kla pin, use the liveness example as a downstream executable.
# The original crate on its own requires an exported archive.
export PATH="$driver:$PATH"
rev=ef5c656fd5d981383dae04b554099c0f3459c422
if [[ ! -d $scratch/kla/.git ]]; then
    git clone -q --no-checkout https://github.com/kixel-ai/kla "$scratch/kla"
    git -C "$scratch/kla" -c advice.detachedHead=false checkout -q "$rev"
fi
cd "$scratch/kla"
[[ $(git rev-parse HEAD) == "$rev" ]] || die "wrong kla pin"
mkdir -p app/src
git show HEAD:Cargo.toml | sed '/^\[workspace\]/a members = ["app"]' >Cargo.toml
cat >app/Cargo.toml <<'TOML'
[package]
name = "example"
version = "0.1.0"
edition = "2024"
[dependencies]
kla = { path = ".." }
[lints]
workspace = true
TOML
{
    echo 'fn main() {'
    sed -n '110,184p' src/liveness.rs | sed 's|^\s*///||'
    echo '}'
} >app/src/main.rs
git show HEAD:src/liveness.rs | sed 's/self.0.get() as usize - 1/{ ::std::eprintln!("class 1"); self.0.get() as usize - 1 }/' >src/liveness.rs
cargo build -q -p example
"$vango" build --no-cache -p example
sed -i 's/class 1/class 2/' src/liveness.rs
"$vango" build --no-cache -v -p example 2>"$scratch/kla.build"
grep -E 'Overlay .*liveness.rs:[0-9]+ index in' "$scratch/kla.build"
target/vango/debug/example >"$scratch/kla.vango" 2>&1
cargo build -q -p example
target/debug/example >"$scratch/kla.cargo" 2>&1
diff -u "$scratch/kla.cargo" "$scratch/kla.vango"
grep -c 'class 2' "$scratch/kla.vango"
cargo test --workspace
"$vango" test --no-clippy --no-cache

# A separate graph with doctests and independent unit tests. Check the marker in
# the integration binary rather than inferring a test splice from the library.
src=$scratch/verdict
if [[ ! -d $src ]]; then checkout_moq "$spec" "$src"; fi
cd "$src"
[[ $(git rev-parse HEAD) == "$(jq -r .rev <<<"$spec")" ]] || die "wrong verdict corpus"
cargo fetch --locked -q
python3 "$bench/vango-verdict.py" "$vango" "$spec" "${1:-5}"
