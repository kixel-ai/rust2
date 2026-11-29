#!/usr/bin/env bash
# Runs moq-relay until the body edit's marker prints, so a body edit's time ends
# when the changed code runs. Usage: moq-relay.sh TARGET-DIR EDITED-FILE RESULT-JSON
#
# Two relays share a cluster session over a Unix socket, with no TLS: one dials
# the other, which then gets a SIGTERM and drains that session. The drain sends
# a GOAWAY (`goaway::Producer::send`) and both sides await `Session::closed`, so
# either body edit's marker prints. The first marker decides the result: `ok`
# when it is the edit's, `stale` when an earlier build's, and `none` when no
# marker prints within 30 seconds. It writes {result, seconds} to RESULT-JSON,
# the seconds from starting the first relay to the first marker, and both
# relays' log beside it, with a .log extension, to show why a run went wrong.
set -euo pipefail
# EPOCHREALTIME's decimal point is the locale's; the deadline below reads it as `.`.
export LC_ALL=C

relay=$1/debug/moq-relay file=$2 result=$3 log=${3%.json}.log
want=$(sed -n 's/.*"rust2 bench edit \([0-9]*\)".*/\1/p' "$file")
[[ -n $want ]] || {
    echo "moq-relay.sh: $file has no body edit marker" >&2
    exit 1
}

# The caller's log filter or relay settings would override the flags below.
unset RUST_LOG "${!MOQ_@}"

tmp=$(mktemp -d)
pids=()
cleanup() {
    ((${#pids[@]} == 0)) || kill -KILL "${pids[@]}" 2>/dev/null || true
    ((${#pids[@]} == 0)) || wait "${pids[@]}" 2>/dev/null || true
    rm -rf "$tmp"
}
trap cleanup EXIT

# Both relays log to one FIFO, read line by line, so each step follows the log
# line it waits on instead of a poll.
mkfifo "$tmp/log"
exec 3<>"$tmp/log"
flags=(--auth-public '**' --log-level info)
start=$EPOCHREALTIME
"$relay" "${flags[@]}" --listen-unix-bind "$tmp/b.sock" --drain-timeout 1s >/dev/null 2>&3 &
pids+=($!)
origin=$!
outcome=none
# In microseconds, from EPOCHREALTIME: SECONDS counts whole seconds, so a read
# timed from it can run up to a second past the deadline.
deadline=$((${start/./} + 30000000))
: >"$log"
# Each read waits only for what is left of the deadline, so no marker counts after it.
while left=$((deadline - ${EPOCHREALTIME/./})) && ((left > 0)); do
    printf -v wait '%d.%06d' $((left / 1000000)) $((left % 1000000))
    IFS= read -r -t "$wait" line <&3 || break
    printf '%s\n' "$line" >>"$log"
    case $line in
        *"rust2 bench edit "*)
            ((${EPOCHREALTIME/./} < deadline)) || break
            got=${line##*rust2 bench edit }
            got=${got%%[!0-9]*}
            [[ $got == "$want" ]] && outcome=ok || outcome=stale
            break
            ;;
        *"listening (unix)"*"$tmp/b.sock"*)
            "$relay" "${flags[@]}" --listen-unix-bind "$tmp/a.sock" --cluster-connect "unix://$tmp/b.sock" >/dev/null 2>&3 &
            pids+=($!)
            ;;
        *"session accepted"*) kill -TERM "$origin" ;;
    esac
done
end=$EPOCHREALTIME

jq -n --arg result "$outcome" --argjson seconds "$(awk -v a="$start" -v b="$end" 'BEGIN { printf "%.6f", b - a }')" \
    '{$result, $seconds}' >"$result"
