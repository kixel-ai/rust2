#!/usr/bin/env bash
# Run from ffi/ by xtask with the pinned nightly on PATH.
set -euo pipefail
# Nested builds of the stable launcher need the PATH from before xtask selected nightly.
ffi() {
    env -u RUSTUP_TOOLCHAIN PATH="$RUST2_STABLE_PATH" just --justfile ../justfile ffi "$@"
}

hooks() (
    [ -n "${RUST2_VALGRIND_INCLUDE:-}" ] || {
        echo "RUST2_VALGRIND_INCLUDE is unset: run this in the bench shell, nix develop .#bench" >&2
        exit 1
    }
    dir=target/hooks
    mkdir -p "$dir"
    flags=(-O2 -fPIC -std=c11 -Wall -Wextra -Werror -isystem "$RUST2_VALGRIND_INCLUDE")
    case " $* " in
        *" static "* | *" addon "*) cc "${flags[@]}" -c moq/bench/hooks.c -o "$dir/hooks.o" ;;
    esac
    for artifact; do
        case "$artifact" in
            static)
                ar rcs "$dir/libhooks.a" "$dir/hooks.o"
                cp moq/bench/hooks.h "$dir/"
                printf 'module Hooks {\n    header "hooks.h"\n    export *\n}\n' >"$dir/module.modulemap"
                ;;
            shared)
                cc "${flags[@]}" -shared -DHOOKS_JNI -isystem "${JAVA_HOME:?}/include" -isystem "$JAVA_HOME/include/linux" moq/bench/hooks.c -o "$dir/libhooks.so"
                ;;
            addon)
                node=$(dirname "$(dirname "$(realpath "$(command -v node)")")")/include/node
                cc "${flags[@]}" -shared -isystem "$node" -I moq/bench moq/bench/hooks-node.c "$dir/hooks.o" -o "$dir/hooks.node"
                ;;
            *)
                echo "hooks: unknown artifact $artifact" >&2
                exit 1
                ;;
        esac
    done
)

# Let only the benchmark's staged runtime force copies or lends, retaining its real memory budget.
field_threshold() (
    sed -e 's/^const LEND = 64;$/&\nlet threshold = LEND;\nexport function fieldThreshold(n = LEND): void { threshold = n; }/' -e 's/return len > LEND/return len > threshold/' "$1" >"$1".tmp
    grep -q 'return len > threshold' "$1".tmp
    mv "$1".tmp "$1"
)

ts_program() (
    dir=target/bench-ts
    rm -rf "$dir"
    mkdir -p "$dir"
    cp -r target/export/moq-web/web "$dir/web"
    field_threshold "$dir/web/rt.ts"
    ffi bench-std web
    cp moq/bench/export.ts moq/bench/browser.ts moq/bench/launch.ts "$dir/"
    # The codec caller's cold start, which bench/ffi/simd128.sh times, beside the binding as it imports it.
    cp moq/bench/caller/cold.ts moq/bench/caller/codec.ts moq/bench/caller/drive.ts "$dir/"
    printf '%s\n' '{"compilerOptions": {"strict": true, "noEmit": true, "noUnusedLocals": true, "noUnusedParameters": true,' \
        '"target": "es2024", "lib": ["es2024", "esnext.disposable", "dom"], "module": "esnext", "moduleResolution": "bundler",' \
        '"allowImportingTsExtensions": true, "verbatimModuleSyntax": true, "erasableSyntaxOnly": true, "skipLibCheck": true, "types": []},' \
        '"include": ["export.ts", "cold.ts", "web/*.ts"], "exclude": ["web/*.d.ts"]}' >"$dir/tsconfig.json"
    tsc -p "$dir"
)

node_bench() (
    src=target/bench-node-src
    mkdir -p "$src"
    sed -e 's|"\./web/|"./node/|' -e '/^const { readFileSync } = /d' \
        -e 's|^await api\.load(readFileSync(process\.argv\[2\]!));$|await api.load();|' moq/bench/export.ts >"$src/export.ts"
    grep -qx 'await api.load();' "$src/export.ts" || {
        echo "node-bench: moq/bench/export.ts no longer loads its module as this rewrites it" >&2
        exit 1
    }
    ffi bench-node
    field_threshold target/bench-node/node/rt.ts
    tsc -p target/bench-node
)

web() {
    ffi standin "$1" web
    ffi run --manifest-path .work/moq-ffi-web/Cargo.toml --target wasm32-wasip1 --out target/export/moq-web
}

bench_android() (
    checkout=${2-}
    sdk=${ANDROID_HOME:?ANDROID_HOME names the Android SDK}
    adb=$sdk/platform-tools/adb
    newest() { find "$1" -mindepth 1 -maxdepth 1 | sort -V | tail -n 1; }
    abi=$("$adb" shell getprop ro.product.cpu.abi | tr -d '\r')
    case "$abi" in
        arm64-v8a) target=aarch64-linux-android ;;
        x86_64) target=x86_64-linux-android ;;
        *)
            echo "bench-android: the Android shell's toolchain has no target for the device's ABI $abi" >&2
            exit 1
            ;;
    esac
    # The export merges the device's API, so its Kotlin and libraries serve both; the API
    # stays staged in target/moq-api, as moq-api leaves it.
    ffi moq-api "$target" "$checkout"
    ffi moq-write "$checkout"
    out=target/export/moq
    dir=target/bench-android
    rm -rf "$dir"
    mkdir -p "$dir/dex"
    # In a directory of its own: this export adds the device's target, so its contract is not
    # the one `bench-run`'s Kotlin, built from the host's alone, loads.
    cargo build --locked --quiet --release --manifest-path "$out/Cargo.toml" --target-dir "$out/target/android-host" --features kotlin
    cargo ndk --target "$abi" --platform 24 --output-dir "$dir/lib" build --locked --quiet --release --manifest-path "$out/Cargo.toml" --features kotlin
    # One jar for both VMs, the Kotlin standard library inside, as R8 reads an app's.
    JAVA_OPTS="-Xmx2g -Xms128M" kotlinc -Werror -cp "$KOTLINX_COROUTINES" "$out/kotlin" moq/bench/export.kt -include-runtime -d "$dir/bench.jar"
    (cd "$dir" && jar xf "$KOTLINX_COROUTINES" META-INF/com.android.tools/r8/coroutines.pro)
    # HotSpot's CPU clock, which ART's run never reaches, is not in Android's library.
    printf '%s\n' '-keep class ExportKt { public static void main(java.lang.String[]); }' '-dontwarn com.sun.management.**' '-dontwarn java.lang.management.**' '-dontwarn org.jetbrains.annotations.**' >"$dir/app.pro"
    java -cp "$(newest "$sdk/build-tools")/lib/d8.jar" com.android.tools.r8.R8 --release --min-api 24 --lib "$(newest "$sdk/platforms")/android.jar" \
        --pg-conf "$out/kotlin/moq.pro" --pg-conf "$dir/META-INF/com.android.tools/r8/coroutines.pro" --pg-conf "$dir/app.pro" \
        --output "$dir/dex" "$dir/bench.jar" "$KOTLINX_COROUTINES"
    device=/data/local/tmp/rust2-bench
    "$adb" shell "rm -rf $device && mkdir -p $device/dalvik-cache"
    "$adb" push --sync "$dir/dex/classes.dex" "$dir/lib/$abi/libmoq.so" "$device" >/dev/null
)

caller_size() (
    rounds=${1-5}
    web "${2-}"
    dir=target/caller-size
    rm -rf "$dir"
    mkdir -p "$dir/caller"
    # Its own target directory, so the bench's `opt-level = 3` module stays fresh beside it. The
    # module's crate is cleaned, so rustc links it again, printing how and keeping the object.
    build=(--manifest-path target/export/moq-web/Cargo.toml --release --target wasm32-wasip1 --target-dir target/export/moq-web/target-s)
    cargo clean --quiet "${build[@]}" -p moq-ffi-ffi
    CARGO_PROFILE_RELEASE_OPT_LEVEL=s cargo rustc --locked --quiet "${build[@]}" --features web --crate-type cdylib \
        -- --print link-args -C save-temps >"$dir/link-args.txt"
    cp moq/bench/launch.ts "$dir/"
    cp moq/bench/caller/*.ts "$dir/caller/"
    cp -r target/export/moq-web/web "$dir/caller/web"
    ffi bench-std caller
    printf '%s\n' '{"compilerOptions": {"strict": true, "noEmit": true, "noUnusedLocals": true, "noUnusedParameters": true,' \
        '"target": "es2024", "lib": ["es2024", "esnext.disposable", "dom"], "module": "esnext", "moduleResolution": "bundler",' \
        '"allowImportingTsExtensions": true, "verbatimModuleSyntax": true, "erasableSyntaxOnly": true, "skipLibCheck": true, "types": []},' \
        '"include": ["caller/codec.ts", "caller/subscriber.ts", "caller/subscribe.ts", "caller/drive.ts", "caller/web/*.ts"], "exclude": ["caller/web/*.d.ts"]}' >"$dir/tsconfig.json"
    tsc -p "$dir"
    bun "$dir/caller/size.ts" "$dir/caller" "$dir/link-args.txt" "$dir/out" "$rounds" >"$dir/report.md"
    cat "$dir/report.md"
)

task=$1
shift
case "$task" in
    web) web "$@" ;;
    ts-program) ts_program ;;
    node-bench) node_bench ;;
    bench-android) bench_android "$@" ;;
    caller-size) caller_size "$@" ;;
    hooks) hooks "$@" ;;
    *)
        echo "unknown benchmark: $task" >&2
        exit 1
        ;;
esac
