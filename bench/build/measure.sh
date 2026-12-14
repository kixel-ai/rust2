# shellcheck shell=bash
# Probe once, before timing. Hosts without user counters still report time and RSS.
counters=(perf stat --no-scale "-x," -e instructions:u)
if ! "${counters[@]}" -- true >/dev/null 2>&1; then
    counters=()
fi

# Like vango-lib.sh, count every child on each core type without extrapolating
# either type's count to the whole run. Keep preparation outside perf.
time_build() { # json log bash-command hyperfine-options...
    local json=$1 log=$2 cmd=$3
    shift 3
    local -a prefix=()
    if ((${#counters[@]})); then
        prefix=("${counters[@]}" -o "$json.perf" --)
    fi
    hyperfine --style none --runs 1 --export-json "$json" --output "$log" "$@" \
        --shell none "$(printf '%q ' "${prefix[@]}" bash -c "{ $cmd; } 2>&1")"
}

# Replace hyperfine's single-core-type count, including when it must be unknown.
build_measurement() { # json
    local instructions=null
    if ((${#counters[@]})); then
        # Only an idle core type can be omitted without losing part of the count.
        instructions=$(awk -F, '
            $3 ~ /instructions/ {
                if ($1 ~ /^[0-9]+$/) sum += $1
                else if ($1 != "<not counted>" || $4 != "0") missing = 1
            }
            END { if (sum && !missing) printf "%.0f", sum; else print "null" }
        ' "$1.perf") || return
    fi
    jq -c --argjson instructions "$instructions" \
        '.results[0].measurements[0] | .instructions.value = $instructions' "$1"
}
