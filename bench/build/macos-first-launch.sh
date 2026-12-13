#!/usr/bin/env bash
# Times the first and second launch of freshly linked, ad-hoc signed code on macOS,
# across the arms in README.md (macOS first launch), with the CPU the code-signing
# daemons (syspolicyd, amfid, XProtect) spend during each launch.
#
#   bench/build/macos-first-launch.sh   # report in .tmp/macos-first-launch/report.md
#
# RUNS (default 8) fresh builds per arm; PAD_MB (default 150) sizes the big arms;
# REAL_BIN adds an arm that re-signs a copy of a real binary (run with REAL_ARGS,
# default --help) under a fresh identifier each run.
set -euo pipefail

src=$(cd "$(dirname "$0")/macos-first-launch" && pwd)
root=$(cd "$src/../../.." && pwd)
out=${OUT:-$root/.tmp/macos-first-launch}
runs=${RUNS:-8}
pad_mb=${PAD_MB:-150}
real_bin=${REAL_BIN:-}
read -r -a real_args <<<"${REAL_ARGS:---help}"

[[ $(uname -s) == Darwin ]] || {
    echo "macos-first-launch: needs macOS" >&2
    exit 1
}

rm -rf "$out"
mkdir -p "$out/fresh"
cd "$out"
samples=$out/samples.tsv
printf 'arm\trun\tlaunch\twall_ms\tcpu_ms\tsyspolicyd_ms\txprotect_ms\tamfid_ms\n' >"$samples"

# CPU seconds of syspolicyd, XProtect (every process), and amfid, in that order.
daemon_cpu() {
    ps -A -o cputime=,comm= | awk '
		function secs(t,   n, f, i, s) { n = split(t, f, ":"); for (i = 1; i <= n; i++) s = s * 60 + f[i]; return s }
		$2 ~ /(^|\/)syspolicyd$/ { p += secs($1) }
		$2 ~ /(^|\/)([Xx][Pp]rotect[A-Za-z]*|xprotectd)$/ { x += secs($1) }
		$2 ~ /(^|\/)amfid$/ { a += secs($1) }
		END { printf "%.2f %.2f %.2f\n", p, x, a }'
}

# Records one sample: arm, run, launch, then the "wall cpu" line a timer printed.
record() {
    local arm=$1 run=$2 launch=$3 before=$4 timing=$5 after wall cpu
    after=$(daemon_cpu)
    read -r wall cpu <<<"$timing"
    awk -v OFS='\t' -v head="$arm $run $launch $wall $cpu" -v b="$before" -v a="$after" 'BEGIN {
		split(head, h, " "); split(b, x, " "); split(a, y, " ")
		print h[1], h[2], h[3], h[4], h[5], int((y[1] - x[1]) * 1000 + 0.5), int((y[2] - x[2]) * 1000 + 0.5), int((y[3] - x[3]) * 1000 + 0.5)
	}' >>"$samples"
}

# Launches an executable through the timer and records it.
spawn() {
    local arm=$1 run=$2 launch=$3 before timing
    shift 3
    before=$(daemon_cpu)
    timing=$(./launch "$@")
    record "$arm" "$run" "$launch" "$before" "$timing"
}

# Asks the warm host for one forked request and records it.
request() {
    local arm=$1 run=$2 launch=$3 req=$4 before timing
    before=$(daemon_cpu)
    echo "$req" >&3
    read -r timing <&4
    [[ $timing != error ]] || {
        echo "macos-first-launch: host request '$req' failed" >&2
        exit 1
    }
    record "$arm" "$run" "$launch" "$before" "$timing"
}

pad() {
    head -c "$(($1 * 1024 * 1024))" /dev/urandom >"pad$1"
}

cc=(clang -O1 -Wno-unused-command-line-argument)

# Built once and launched twice up front, so their own first-launch cost is paid.
pad "$pad_mb"
pad 5
"${cc[@]}" "$src/launch.c" -o launch
"${cc[@]}" -dynamiclib "$src/warm.c" -install_name "$out/libwarm.dylib" \
    -Wl,-sectcreate,__TEXT,__pad,"pad$pad_mb" -o libwarm.dylib
"${cc[@]}" "$src/host.c" -L. -lwarm -o host
"${cc[@]}" -DUNIQ='"warmup"' -DWARM "$src/main.c" -L. -lwarm -o warmup
for _ in 1 2; do
    ./launch ./warmup >/dev/null
done

mkfifo host.in host.out
./host <host.in >host.out &
host_pid=$!
exec 3>host.in 4<host.out
trap 'exec 3>&-; wait "$host_pid" || true' EXIT
for _ in 1 2 3; do
    echo none >&3
    read -r _ <&4
done

{
    sw_vers
    echo "machine: $(uname -m), $(sysctl -n hw.ncpu) CPUs"
    echo "DevToolsSecurity: $(DevToolsSecurity -status 2>&1)"
    echo "spctl: $(spctl --status 2>&1)"
    echo "load before: $(sysctl -n vm.loadavg)"
} >context.txt

for run in $(seq 1 "$runs"); do
    f=fresh/$run
    mkdir -p "$f"
    u="-DUNIQ=\"run$run-$$-$RANDOM\""
    "${cc[@]}" "$u" "$src/main.c" -o "$f/a0"
    "${cc[@]}" "$u" "$src/main.c" -Wl,-sectcreate,__TEXT,__pad,"pad$pad_mb" -o "$f/a$pad_mb"
    "${cc[@]}" "$u" -DWARM "$src/main.c" -L. -lwarm -o "$f/b0"
    "${cc[@]}" "$u" -DWARM "$src/main.c" -L. -lwarm -Wl,-sectcreate,__TEXT,__pad,pad5 -o "$f/b5"
    "${cc[@]}" "$u" -dynamiclib "$src/patch.c" -L. -lwarm -o "$f/c0.dylib"
    "${cc[@]}" "$u" -dynamiclib "$src/patch.c" -L. -lwarm -Wl,-sectcreate,__TEXT,__pad,pad5 -o "$f/c5.dylib"
    if [[ -n $real_bin ]]; then
        cp "$real_bin" "$f/real"
        codesign -f -s - -i "macos-first-launch.$run.$$.$RANDOM" "$f/real" 2>/dev/null
    fi

    for launch in first second; do
        spawn a0 "$run" "$launch" "$f/a0"
        spawn "a$pad_mb" "$run" "$launch" "$f/a$pad_mb"
        spawn b0 "$run" "$launch" "$f/b0"
        spawn b5 "$run" "$launch" "$f/b5"
        request c-fork "$run" "$launch" none
        request c0 "$run" "$launch" "dlopen $PWD/$f/c0.dylib"
        request c5 "$run" "$launch" "dlopen $PWD/$f/c5.dylib"
        if [[ -n $real_bin ]]; then
            spawn real "$run" "$launch" "$f/real" "${real_args[@]}"
        fi
    done
done

echo "load after: $(sysctl -n vm.loadavg)" >>context.txt
xattr -l "fresh/1/a0" >xattr.txt 2>&1 || true
codesign -dv "fresh/1/a0" >codesign.txt 2>&1 || true

# Median per arm and launch.
{
    echo '# macOS first launch'
    echo
    echo '```'
    cat context.txt
    echo '```'
    echo
    echo "Medians of $runs fresh builds. cpu is the launched process's own; the last three are CPU each daemon spent during the launch, from \`ps\` at 10 ms resolution, including other processes' work on a shared host."
    echo
    echo '| arm | launch | wall ms | cpu ms | min wall | max wall | syspolicyd ms | XProtect ms | amfid ms |'
    echo '| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |'
    tail -n +2 "$samples" | sort -t $'\t' -k1,1 -k3,3 -s | awk -F '\t' '
		function median(a, n,   i, j, t) {
			for (i = 2; i <= n; i++) for (j = i; j > 1 && a[j-1] > a[j]; j--) { t = a[j]; a[j] = a[j-1]; a[j-1] = t }
			return n % 2 ? a[(n+1)/2] : (a[n/2] + a[n/2+1]) / 2
		}
		function flush() {
			if (n == 0) return
			lo = w[1]; hi = w[1]; for (i = 2; i <= n; i++) { if (w[i] < lo) lo = w[i]; if (w[i] > hi) hi = w[i] }
			printf "| %s | %s | %.1f | %.1f | %.1f | %.1f | %.0f | %.0f | %.0f |\n", key1, key2, median(w, n), median(c, n), lo, hi, median(p, n), median(x, n), median(a, n)
			n = 0
		}
		{ if ($1 != key1 || $3 != key2) { flush(); key1 = $1; key2 = $3 } n++; w[n] = $4; c[n] = $5; p[n] = $6; x[n] = $7; a[n] = $8 }
		END { flush() }'
} >report.md
cat report.md
