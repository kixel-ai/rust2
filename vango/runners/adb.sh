#!/usr/bin/env bash
# Run a test binary on an Android device or emulator, as Cargo's and Vango's runner:
#   CARGO_TARGET_X86_64_LINUX_ANDROID_RUNNER=/path/to/vango/runners/adb.sh
# Run `adb start-server` first: a server that a test starts ends with that test's batch, and parallel
# batches would lose it. adb picks the device from ANDROID_SERIAL and its server from
# ANDROID_ADB_SERVER_PORT.
# The device has its own filesystem, so the binary runs in a private directory there and cannot
# read the package's fixtures. Vango's events are copied back while the tests run.
set -euo pipefail

port=${ANDROID_ADB_SERVER_PORT:-5037}
if ! (exec 3<>"/dev/tcp/127.0.0.1/$port") 2>/dev/null; then
    echo "adb.sh: no adb server on port $port; run \`adb start-server\` first" >&2
    exit 1
fi

exe=$1
shift
quote() { printf "'%s' " "${1//\'/\'\\\'\'}"; }

dir=$(adb shell mktemp -d /data/local/tmp/vango.XXXXXX </dev/null)
adb push "$exe" "$dir/test" </dev/null >/dev/null

env="TMPDIR=$dir "
for name in RUST_BACKTRACE RUST_LOG VANGO_NATIVE_FORMAT; do
    if [[ -n ${!name+set} ]]; then env+="$name=$(quote "${!name}")"; fi
done
tail=
if [[ -n ${VANGO_EVENTS:-} ]]; then
    # The adapter writes only to a file that exists and is empty.
    adb shell "touch $dir/events" </dev/null
    env+="VANGO_EVENTS=$dir/events "
    adb exec-out "tail -c +1 -f $dir/events" </dev/null >>"$VANGO_EVENTS" &
    tail=$!
fi
args=
for arg in "$@"; do args+=$(quote "$arg"); done

# Vango kills this script when a test hangs, which ends the device's stdin but not its processes.
# A shell there waits for that end to kill the test, its follower and its files. The pipe gives
# adb an input that stays open and empty for as long as this script lives. The watcher uses the
# builtin read, since a child outliving it would hold the connection open.
pipe=$(mktemp -d)
mkfifo "$pipe/open"
exec 4<>"$pipe/open"
rm -r "$pipe"
clean="rm -rf $dir; pkill -f $dir"
status=0
adb shell "cd $dir && exec 3<&0
$env./test $args </dev/null 3<&- &
test=\$!
(read -r _ <&3; kill -9 \$test; $clean) >/dev/null 2>&1 &
watch=\$!
wait \$test
status=\$?
kill \$watch
exit \$status" <&4 || status=$?

if [[ -n $tail ]]; then
    # Stop following, then copy what it had yet to send.
    kill "$tail" 2>/dev/null || true
    wait "$tail" 2>/dev/null || true
    copied=$(wc -c <"$VANGO_EVENTS")
    adb exec-out "tail -c +$((copied + 1)) $dir/events" </dev/null >>"$VANGO_EVENTS"
fi
# pkill also matches the shell that runs it.
adb shell "$clean" </dev/null >/dev/null 2>&1 || true
exit "$status"
