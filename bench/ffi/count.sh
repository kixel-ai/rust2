#!/usr/bin/env bash
# Run from ffi/ by xtask with the pinned nightly on PATH.
set -euo pipefail
# The programs' switch to one round a case.
export RUST2_COUNT=1
# The programs' options follow these, so only a subcommand that counts takes them.
case "${1-}" in
    run | compare) ;;
    *)
        echo "count: run or compare, then swole's options" >&2
        exit 1
        ;;
esac
for arg; do
    # swole takes every arg after -- as cargo's, which would swallow the programs,
    # and the programs are this recipe's to name.
    case "$arg" in
        --)
            echo "count: the programs take no cargo args" >&2
            exit 1
            ;;
        --build | --build=* | --program | --program=*)
            echo "count: $arg is this recipe's own" >&2
            exit 1
            ;;
    esac
done
args=("$@")
shift
if [ "${args[0]}" = compare ] && [ "$#" -gt 0 ]; then shift; fi
while [ "$#" -gt 0 ]; do
    case "$1" in
        --benchmarks | --jobs | --out)
            [ "$#" -ge 2 ] || {
                echo "count: $1 takes a value" >&2
                exit 1
            }
            if [ "$1" = --benchmarks ]; then benchmarks=$2; fi
            shift
            ;;
    esac
    shift
done
read -r -a langs <<<"${RUST2_COUNT_LANGS-rust c cpp moq-c python ts-node}"
for lang in "${langs[@]}"; do
    case "$lang" in
        rust | c | cpp | moq-c | python | ts-node | kotlin | swift | go) ;;
        *)
            echo "count: unknown language $lang" >&2
            exit 1
            ;;
    esac
done
if [ -n "${benchmarks+x}" ]; then
    # The second field in each metric name is its language. Swole still checks
    # the case names and handles --allow-missing after the programs run.
    selected=$(
        python3 -I - "$benchmarks" "${langs[@]}" <<'PY'
import sys

with open(sys.argv[1], encoding="utf-8", newline="\n") as benchmarks:
    names = {name for line in benchmarks if (name := line.strip())}
wanted = {fields[1] for name in names if len(fields := name.split("::", 2)) == 3}
langs = [lang for lang in sys.argv[2:] if ("ts" if lang == "ts-node" else lang) in wanted]
if not langs:
    if names:
        sys.exit("count: no benchmark is named " + ", ".join(sorted(names)))
    sys.exit("count: no benchmark ran")
print(" ".join(langs))
PY
    )
    read -r -a langs <<<"$selected"
fi
# Swole runs both commands in each revision's ffi/. Select its root even when
# an older comparison base still has a local justfile.
just="just --justfile ../justfile ffi"
export PATH="$RUST2_STABLE_PATH"
unset RUSTUP_TOOLCHAIN
programs=()
for lang in "${langs[@]}"; do
    programs+=(--program "$just bench-program $lang")
done
# Older compare bases ignore the selection and still run their own bench-build.
swole "${args[@]}" --build "RUST2_COUNT_LANGS=$(printf %q "${langs[*]}") $just bench-build" "${programs[@]}"
