#!/usr/bin/env bash
# Run from ffi/ by xtask with the pinned nightly on PATH.
set -euo pipefail
# Nested builds of the stable launcher need the PATH from before xtask selected nightly.
ffi() {
    PATH="$RUST2_STABLE_PATH" just --justfile ../justfile ffi "$@"
}

bench_langs=(rust c cpp moq-c kotlin python swift go ts-node ts-addon ts-chromium ts-firefox)

bench_rust() (
    # The floor: the stand-in's API called from Rust, resolved as the export is, its cases
    # counted through swole's harness at this checkout's own flake.lock pin, so a compare's
    # base builds with its own harness while both sides count under the shell's one runner.
    # prefetch, unlike `flake metadata`, realizes the source, which a fresh runner lacks.
    rm -rf target/bench-rust
    mkdir -p target/bench-rust
    root=$(dirname "$PWD")
    swole=$(jq -r '.nodes[.nodes.root.inputs.swole].locked | "github:\(.owner)/\(.repo)/\(.rev)?narHash=\(.narHash | @uri)"' "$root/flake.lock")
    swole=$(nix flake prefetch --json "$swole" | jq -r .storePath)/crates/swole
    printf '[package]\nname = "bench"\nversion = "0.0.0"\nedition = "2024"\npublish = false\n\n[[bin]]\nname = "bench"\npath = "%s"\n\n[dependencies]\nlibc = "0.2"\nmoq = { package = "moq-ffi", path = "%s" }\nswole = { path = "%s" }\n\n[workspace]\n' "$PWD/moq/bench/export.rs" "$PWD/.work/moq-ffi" "$swole" >target/bench-rust/Cargo.toml
    cp .work/moq-ffi/Cargo.lock target/bench-rust/Cargo.lock
    # The program's own flag, so moq builds as bench-run's export does: its path relative to
    # the repository, as the harness names a benchmark by.
    cargo rustc --quiet --release --manifest-path target/bench-rust/Cargo.toml -- "--remap-path-prefix=$root/="
)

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

bench_build() (
    [ -n "${LIBCLANG_PATH:-}" ] || {
        echo "LIBCLANG_PATH is unset: run this in the bench shell, nix develop .#bench" >&2
        exit 1
    }
    checkout=${1-}
    if [[ -v RUST2_COUNT_LANGS ]]; then
        read -r -a langs <<<"$RUST2_COUNT_LANGS"
    else
        langs=("${bench_langs[@]}")
    fi
    needs() {
        local lang
        for lang; do
            if [[ " ${langs[*]} " == *" $lang "* ]]; then return 0; fi
        done
        return 1
    }
    features=()
    if needs python; then features+=(python); fi
    if needs c cpp swift go; then features+=(c); fi
    if needs kotlin; then features+=(kotlin); fi
    if needs ts-addon; then features+=(node); fi
    if [ -n "${features[*]-}" ]; then
        ffi moq-export "$checkout" "${features[@]}"
    elif needs rust; then
        ffi standin "$checkout"
    elif needs moq-c && [ -z "$checkout" ]; then
        ffi moq-pin
    fi
    if needs ts-node ts-chromium ts-firefox; then
        web "$checkout"
        cargo build --locked --quiet --release --manifest-path target/export/moq-web/Cargo.toml --target wasm32-wasip1 --features web
        ts_program
    fi
    if needs ts-addon; then node_bench; fi
    artifacts=()
    if needs c cpp moq-c swift go; then artifacts+=(static); fi
    if needs kotlin python; then artifacts+=(shared); fi
    if needs ts-node; then artifacts+=(addon); fi
    if [ -n "${artifacts[*]-}" ]; then hooks "${artifacts[@]}"; fi
    # Only the timing benchmark measures the installed exporter's release build.
    if [ -z "${RUST2_COUNT_LANGS+x}" ]; then cargo build --locked --quiet --release; fi
    src=${checkout:-../.work/moq/ffi}
    out=target/export/moq
    hooks=$PWD/target/hooks
    for lang in "${langs[@]}"; do
        case "$lang" in
            rust) bench_rust ;;
            c)
                cc -O2 -std=c11 -Wall -Wextra -Werror -I "$out/include" -I "$hooks" moq/bench/export.c "$out/target/release/libmoq.a" "$hooks/libhooks.a" -lpthread -ldl -lm -o target/bench-export
                ;;
            cpp)
                c++ -O2 -std=c++17 -Wall -Wextra -Werror -I "$out/include" -I "$hooks" moq/bench/export.cpp "$out/target/release/libmoq.a" "$hooks/libhooks.a" -lpthread -ldl -lm -o target/bench-export-cpp
                ;;
            moq-c)
                # libmoq's header is written to its build script's output directory.
                moqc=$(cd "$src" && cargo build --locked --quiet --release --package libmoq --message-format=json |
                    jq -r 'select(.reason == "build-script-executed" and (.package_id | contains("libmoq#"))) | .out_dir')
                cc -O2 -std=c11 -Wall -Wextra -Werror -I "$moqc/include" -I "$hooks" moq/bench/moq-c.c "$src/target/release/libmoq.a" "$hooks/libhooks.a" -lpthread -ldl -lm -o target/bench-moq-c
                ;;
            go)
                ffi bench-go
                # Set the include path without overriding cgo's default -O2 -g.
                (cd target/bench-go && CGO_CPPFLAGS="-I$hooks" CGO_LDFLAGS="$hooks/libhooks.a" GOFLAGS=-buildvcs=false go build -o bench .)
                ;;
            kotlin)
                rm -rf target/bench-kt
                # moq's Kotlin outgrows the 512 MiB heap kotlinc's launcher defaults to.
                JAVA_OPTS="-Xmx2g -Xms128M" kotlinc -Werror -cp "$KOTLINX_COROUTINES" "$out/kotlin" moq/bench/export.kt -d target/bench-kt
                ;;
            swift)
                ffi bench-swift
                ;;
        esac
    done
)

load() (
    if [[ $OSTYPE == darwin* ]]; then
        sysctl -n vm.loadavg | awk '{ print $2 }'
    else
        awk '{ print $1 }' /proc/loadavg
    fi
)

bench_run() (
    rounds=${1-3}
    out=target/export/moq
    mkdir -p target/bench
    raw=target/bench/raw.tsv
    : >"$raw"
    # Each program prints a case, its wall time, and its CPU time a line; this prefixes its
    # language and round, and suffixes the load average over the run, the mean of the
    # 1-minute averages before and after it.
    run() {
        local lang=$1 before after
        before=$(load)
        ../bench/ffi/bench-program.sh "$lang" >target/bench/run.tsv
        after=$(load)
        awk -v lang="$lang" -v round="$r" -v loadavg="$(echo "$before $after" | awk '{ print ($1 + $2) / 2 }')" -F '\t' \
            'NF == 3 { print lang "\t" round "\t" $1 "\t" $2 "\t" $3 "\t" loadavg; next } { print "bench: " lang ": unexpected line: " $0 > "/dev/stderr"; exit 1 }' \
            target/bench/run.tsv >>"$raw"
    }
    # The export, native and web, and the generated crate's release build, each beside moq's
    # own of the same crates, from an emptied target and without a compiler cache, so nothing
    # is served cached; and each export again warm, through mbx: a step, its round, wall and
    # CPU seconds, peak RSS in bytes, and the load average.
    builds=target/bench/build.tsv
    : >"$builds"
    scratch=$PWD/target/bench/scratch
    # Without mbx's Cargo shim, whose compiler cache an emptied target does not empty.
    uncached=(-u RUSTC_WRAPPER -u CARGO PATH="$(echo "$PATH" | tr : '\n' | grep -vxF "$RUST2_CARGO_SHIM" | paste -sd: -)")
    # Through it, into a store of the round's and export's own and no remote, which only the
    # export before the warm one fills, as an earlier CI run or another checkout would.
    cached=(MBX_REMOTE_MODE=write-only MBX_REMOTE_TRUST_WRITES=false)
    # Its store's objects are read-only.
    wipe() {
        if [ -d "$scratch" ]; then chmod -R u+w "$scratch"; fi
        rm -rf "$scratch"
    }
    # The step, `uncached` or the store under the scratch directory to cache through, and the
    # command, run from an emptied target; a step named `-` records nothing.
    measure() {
        local step=$1 before after via
        if [ "$2" = uncached ]; then via=("${uncached[@]}"); else via=("${cached[@]}" MBX_CACHE_DIR="$scratch/$2"); fi
        shift 2
        rm -rf "$scratch/target"
        before=$(load)
        line=$(env "${via[@]}" CARGO_TARGET_DIR="$scratch/target" python3 -I ../bench/ffi/measure.py "$@")
        after=$(load)
        [ "$step" = - ] || printf '%s\t%s\t%s\t%s\n' "$step" "$r" "$line" "$(echo "$before $after" | awk '{ print ($1 + $2) / 2 }')" >>"$builds"
    }
    build() {
        wipe
        local ffi=../nightly/target/release/rust2-ffi
        local native=(--manifest-path .work/moq-ffi/Cargo.toml --out "$scratch/moq")
        local web=(--manifest-path .work/moq-ffi-web/Cargo.toml --target wasm32-wasip1 --out "$scratch/moq-web")
        # Each export writes into an emptied output too, as the cold one does.
        for step in export:uncached -:mbx-native export-warm:mbx-native; do
            rm -rf "$scratch/moq"
            measure "${step%:*}" "${step#*:}" "$ffi" "${native[@]}"
        done
        for step in web:uncached -:mbx-web web-warm:mbx-web; do
            rm -rf "$scratch/moq-web"
            measure "${step%:*}" "${step#*:}" "$ffi" "${web[@]}"
        done
        measure check uncached cargo check --quiet --release --lib --manifest-path .work/moq-ffi/Cargo.toml
        measure generated uncached cargo build --locked --quiet --release --manifest-path "$scratch/moq/Cargo.toml" --features kotlin,node
        measure moq uncached cargo build --quiet --release --lib --manifest-path .work/moq-ffi/Cargo.toml
        wipe
    }
    for r in $(seq "$rounds"); do
        build
        for lang in "${bench_langs[@]}"; do
            run "$lang"
        done
    done
    python3 -I ../bench/ffi/report.py "$raw" "$builds" "$out" target/export/moq-web target/bench-ts/export.ts >target/bench/report.md
    cat target/bench/report.md
)

bench_android() (
    rounds=${1-3}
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
    # As bench-run does: each program's lines prefixed by its language and round, and
    # suffixed by the host's load average over the run.
    raw=$dir/raw.tsv
    : >"$raw"
    run() {
        local lang=$1 before after
        shift
        before=$(load)
        "$@" | tr -d '\r' >"$dir/run.tsv"
        after=$(load)
        awk -v lang="$lang" -v round="$round" -v loadavg="$(echo "$before $after" | awk '{ print ($1 + $2) / 2 }')" -F '\t' \
            'NF == 3 { print lang "\t" round "\t" $1 "\t" $2 "\t" $3 "\t" loadavg; next } { print "bench-android: " lang ": unexpected line: " $0 > "/dev/stderr"; exit 1 }' \
            "$dir/run.tsv" >>"$raw"
    }
    for round in $(seq "$rounds"); do
        run kotlin java -Djava.library.path="$out/target/android-host/release" -cp "$dir/bench.jar:$KOTLINX_COROUTINES" ExportKt
        # dalvikvm interprets on Android 9 unless told to JIT, as an app's runtime does.
        run kotlin-art "$adb" shell "ANDROID_DATA=$device dalvikvm -Xusejit:true -Djava.library.path=$device -cp $device/classes.dex ExportKt"
    done
    {
        printf '## Kotlin on HotSpot and ART\n\nART: Android %s (API %s), %s, %s cores.\n\n' \
            "$("$adb" shell getprop ro.build.version.release | tr -d '\r')" "$("$adb" shell getprop ro.build.version.sdk | tr -d '\r')" "$abi" "$("$adb" shell grep -c ^processor /proc/cpuinfo | tr -d '\r')"
        python3 -I ../bench/ffi/report.py "$raw"
    } >"$dir/report.md"
    cat "$dir/report.md"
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

self_profile() (
    ffi standin "${1-}"
    ffi standin "${1-}" web
    cargo build --locked --quiet --release
    ffi=../nightly/target/release/rust2-ffi
    dir=$PWD/target/self-profile
    rm -rf "$dir"
    # Without mbx's Cargo shim, whose compiler cache would leave a crate unprofiled.
    uncached=(-u RUSTC_WRAPPER -u CARGO PATH="$(echo "$PATH" | tr : '\n' | grep -vxF "${RUST2_CARGO_SHIM:-}" | paste -sd: -)")
    profile() {
        local name=$1
        shift
        mkdir -p "$dir/$name/profile"
        env "${uncached[@]}" CARGO_TARGET_DIR="$dir/$name/target" RUSTFLAGS="-Zself-profile=$dir/$name/profile" \
            python3 -I ../bench/ffi/measure.py "$ffi" --out "$dir/$name/out" "$@" >"$dir/$name/measure.tsv"
    }
    profile api --manifest-path fixtures/api/Cargo.toml -- --profile dev --features doubled
    profile moq --manifest-path .work/moq-ffi/Cargo.toml
    profile moq-web --manifest-path .work/moq-ffi-web/Cargo.toml --target wasm32-wasip1
    nix shell nixpkgs#measureme --command python3 -I ../bench/ffi/self_profile.py "$dir" api moq moq-web >"$dir/report.md"
    cat "$dir/report.md"
)

task=$1
shift
case "$task" in
    bench)
        bench_build "$@"
        bench_run
        ;;
    bench-build) bench_build "$@" ;;
    bench-run) bench_run "$@" ;;
    bench-android) bench_android "$@" ;;
    caller-size) caller_size "$@" ;;
    self-profile) self_profile "$@" ;;
    hooks) hooks "$@" ;;
    bench-rust) bench_rust ;;
    *)
        echo "unknown benchmark: $task" >&2
        exit 1
        ;;
esac
