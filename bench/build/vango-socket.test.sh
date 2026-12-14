#!/usr/bin/env bash
# Usage: vango-socket.test.sh <directory containing vangod>, in the build-experiments shell.
set -euo pipefail
release=$(realpath "${1:?pass the directory containing vangod}")
bench=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=bench/build/vango-lib.sh
source "$bench/vango-lib.sh"

# vangod rejects group-writable ancestors of the cache store.
umask 022
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
# Longer than sockaddr_un.sun_path even before the benchmark appends its scratch path.
checkout=$root/$(printf '%0120d' 0)
mkdir "$checkout"
cd "$checkout"
export TMPDIR=$checkout
for expected in 0 42; do
    scratch=$checkout/.tmp/vango-bench/$expected
    mkdir -p "$scratch"
    set +e
    (
        set -e
        init_daemons
        echo "$sockets" >"$scratch/sockets"
        [[ $(stat -c %a "$sockets") == 700 ]] || die "socket directory is not private"
        start_peers
        for name in a b; do
            "$release/vangod" --socket "$sockets/$name.sock" stats >/dev/null || die "cannot reach $name"
        done
        exit "$expected"
    )
    status=$?
    set -e
    sockets=$(cat "$scratch/sockets")
    [[ $status == "$expected" ]] || die "expected exit $expected, got $status"
    [[ ! -e $sockets ]] || die "socket directory leaked: $sockets"
done
