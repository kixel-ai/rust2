#!/usr/bin/env bash
set -euo pipefail
dir=$PWD/.tmp/views
# Let the count recipe launch this fixture instead of building the moq stand-in.
ln -sfn "$PWD/xtask" "$dir/xtask"
mkdir -p "$dir/ffi"
cd "$dir"
cat >justfile <<'JUST'
ffi recipe *args:
    @case "{{recipe}}" in bench-build) test -x timing ;; bench-program) exec ./timing {{args}} ;; *) exec ../../target/xtask/debug/xtask ffi {{recipe}} {{args}} ;; esac
JUST
RUST2_COUNT_LANGS="c python" just ffi count run --out "$dir/counts.json"
for lang in c python; do
    PYTHONMALLOC=malloc ./allocations "$lang" >"$lang.alloc"
    for i in 1 2 3 4 5; do
        taskset -c 3 ./timing "$lang" >"$lang.$i"
    done
done
