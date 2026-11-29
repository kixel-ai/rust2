#!/usr/bin/env bash
# bench-run's program loop alone, without its build timing: each language's program a round,
# into target/spike/raw.tsv, run from ffi/ in the bench shell.
set -euo pipefail
rounds=${1:-3}
shift || true
langs=${*:-rust c cpp kotlin python swift go dart csharp ts-node ts-addon ts-chromium ts-firefox react-native}
raw=target/spike/raw.tsv
load() { awk '{ print $1 }' /proc/loadavg; }
for r in $(seq "$rounds"); do
	for lang in $langs; do
		before=$(load)
		if ! just bench-program "$lang" > target/spike/run.tsv 2> target/spike/$lang.err; then
			echo "spike: $lang failed in round $r" >&2
			tail -5 target/spike/$lang.err >&2
			continue
		fi
		after=$(load)
		awk -v lang="$lang" -v round="$r" -v loadavg="$(echo "$before $after" | awk '{ print ($1 + $2) / 2 }')" -F '\t' \
			'NF == 3 { print lang "\t" round "\t" $1 "\t" $2 "\t" $3 "\t" loadavg }' target/spike/run.tsv >> "$raw"
		echo "spike: $lang round $r done" >&2
	done
done
