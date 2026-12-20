#!/usr/bin/env bash
# Run in the bench shell from the repo root. Only edit a disposable generated
# package. Never add a policy branch or a switch to the shipped addon.
set -euo pipefail
mkdir -p .tmp
dir=$(mktemp -d "$PWD/.tmp/node-policies.XXXXXX")
trap 'rm -rf "$dir"' EXIT
mkdir -p "$dir/src" "$dir/node_modules/@rust2"
cat >"$dir/Cargo.toml" <<'TOML'
[package]
name = "fields"
version = "0.0.0"
edition = "2024"
publish = false
[dependencies]
bytes = "1"
[workspace]
TOML
cat >"$dir/src/lib.rs" <<'RS'
pub struct Frame {
    pub timestamp: u32,
    pub payload: bytes::Bytes,
    pub created: u32,
}
impl Frame {
    pub fn new(timestamp: u32, data: &[u8]) -> Self {
        Self { timestamp, payload: bytes::Bytes::copy_from_slice(data), created: 1 }
    }
}
pub fn bench_read_back(value: Frame) -> Frame { value }
RS
export RUST2_STD="$PWD/ffi/std"
just ffi run --manifest-path "$dir/Cargo.toml" --out "$dir/out"
just ffi run --std "$dir/std"
cp -R "$dir/std/web" "$dir/node_modules/@rust2/std"
# Reuse the actual Node field loop, including disposal, payload access and warmup.
{
    echo 'import * as api from "./out/node/index.js";'
    echo 'import * as FrameFrame from "./out/node/Frame.js";'
    echo 'import * as std from "@rust2/std";'
    echo 'const next = () => 1;'
    sed -n '/^type Hooks =/,/^const hooks =/p; /^const gc =/,/^let sink =/p' ffi/moq/bench/export.ts
    sed 's/size <= 64/size <= limit/; s/size > 64/size > limit/' ffi/moq/bench/fields-node.ts
    echo 'const limit = Number(process.argv[2]);'
    echo 'recordFields(true);'
    echo 'for (const [key, value] of recordFields(false)) console.log(key, value.cpu, value.wall);'
} >"$dir/run.mts"
src="$dir/out/src/node/rt.rs"
cp "$src" "$dir/original"
for variant in named cached; do
    for limit in 0 1048576; do
        sed "s/b.len <= 64/b.len <= $limit/" "$dir/original" >"$src"
        if [[ $variant == cached ]]; then
            # Baseline Node-API cannot reference strings directly. Keep the three
            # property names on a rooted array and use napi_set_property.
            sed -i '
                /^helpers! {/a\            Keys,
                /cx.put(Key::Snapshot,/i\            cx.put(Key::Keys, cx.array(\&[cx.str("timestamp"), cx.str("payload"), cx.str("created")])?);
                /pub fn set(\&self, v: Value, k: \&CStr, x: Value)/a\        if let Some(i) = [c"timestamp", c"payload", c"created"].iter().position(|name| *name == k) {\n            let key = self.at(self.cached(Key::Keys), i as u32)?;\n            return self.status(unsafe { (api().set_property)(self.env, v, key, x) });\n        }
            ' "$src"
            grep -q 'self.cached(Key::Keys)' "$src"
        fi
        cargo build --quiet --manifest-path "$dir/out/Cargo.toml" --features node --release --target-dir "$dir/build"
        cp "$dir/build/release/libfields.so" "$dir/out/node/fields.node"
        echo "$variant limit=$limit"
        node "$dir/run.mts" "$limit"
    done
done
