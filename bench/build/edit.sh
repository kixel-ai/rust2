#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C
die() {
    echo "bench: $*" >&2
    exit 1
}

# The incremental scenarios rewrite one marker, so every run is a real edit that
# reaches codegen: a function appended to a crate root or, given the line that
# opens a function's body, a statement at the top of that body. A rewrite moves
# no other line.

file=$1
line=${2:-}
[[ -f $file ]] || die "edit target $file does not exist"
sed '/__rust2_bench_edit/d' "$file" >"$file.rust2-bench"
mv "$file.rust2-bench" "$file"
if [[ -z $line ]]; then
    printf '#[doc = "rust2 bench edit"] pub fn __rust2_bench_edit() -> u64 { %s }\n' "${EPOCHREALTIME/./}" >>"$file"
    exit 0
fi
# A statement, not a binding, so an async body holds nothing new across an await.
# It prints, so a run can tell this edit's code from an earlier build's.
awk -v line="$line" -v stmt="::std::eprintln!(\"rust2 bench edit ${EPOCHREALTIME/./}\"); // __rust2_bench_edit" '
        { print; text = $0; sub(/^[ \t]+/, "", text) }
        text == line { found++; print stmt }
        END { exit found != 1 }' "$file" >"$file.rust2-bench" ||
    { rm -f "$file.rust2-bench" && die "$file has no single line \`$line\`"; }
mv "$file.rust2-bench" "$file"
exit 0
