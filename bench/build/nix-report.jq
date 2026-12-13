# Renders a `just bench-nix` run as Markdown. Inputs: $host (host.json),
# $results (results.jsonl), and $generate (crate2nix's generate timings). Run
# with `jq -n -r`.

def fixed(p): (. * pow(10; p) | round) / pow(10; p) | tostring;
def secs: if . == null then "-" elif . < 10 then fixed(2) else fixed(1) end;
def giga: if . == null then "n/a" else (. / 1e9 | round | tostring) + "G" end;
def pct: (. * 100 | fixed(1)) as $p | if . > 0 then "+\($p)%" else "\($p)%" end;
def vs($base): if $base == null or $base == 0 or . == null then "-" else . / $base - 1 | pct end;
def count: if . == null then "-" else tostring end;
def row: "| " + join(" | ") + " |";

$host[0] as $h
| ["clean", "second-package", "edit-hub", "lock-bump"] as $scenarios
| ($results | map({key: "\(.scenario)/\(.variant)", value: .}) | from_entries) as $by
| ($results | map(.variant) | unique) as $variants
| [
	"# Nix build benchmark",
	"",
	"\($h.date) on \($h.cpu) (\($h.cpus) CPUs, \($h.memory)), \($h.os).",
	"rust2 `\($h.rust2[:12])`; moq `\($h.moq[:12])`\(if ($h.patch // "") != "" then " with patch `\($h.patch)`" else "" end); \($h.rustc); \($h.nix); \($h.mbx); \($h.crate2nix).",
	"",
	"One build per row: CPU seconds (user plus system time of every process it ran) and retired instructions.",
	"Instructions barely move with machine load, so they are the comparison on a busy host; `vs crate2nix` compares them.",
	"Each variant runs the scenarios in this order on one store, so every row after `clean` starts warm.",
	"Evaluation is timed apart, and the totals add it.",
	"`compiled` counts compilations that ran rustc, as the crate derivations crate2nix built and mbx's misses; `restored` counts mbx's hits.",
	"",
	(["scenario", "variant", "CPU", "instructions", "vs crate2nix", "wall", "eval CPU", "compiled", "restored"] | row),
	"| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
	(
		$scenarios[] as $s
		| $variants[] as $v
		| $by["\($s)/\($v)"] // empty
		| [
			$s,
			$v,
			(.build.cpu | secs),
			(.build.instructions | giga),
			(if $v == "crate2nix" then "base" else .build.instructions | vs($by["\($s)/crate2nix"].build.instructions) end),
			(.build.wall | secs),
			(.eval.cpu | secs),
			(.compiled | count),
			(.restored | count)
		]
		| row
	),
	"",
	(["variant", "total CPU", "total instructions", "vs crate2nix"] | row),
	"| --- | ---: | ---: | ---: |",
	(
		# A variant with no evaluation adds none; a measurement a phase lacks leaves the total unknown.
		def total($v; f): $results | map(select(.variant == $v) | [(.build | f), (if .eval == null then 0 else .eval | f end)])
			| flatten | if any(. == null) then null else add end;
		total("crate2nix"; .instructions) as $base
		| $variants[] as $v
		| [$v, (total($v; .cpu) | secs), (total($v; .instructions) | giga),
			(if $v == "crate2nix" then "base" else total($v; .instructions) | vs($base) end)]
		| row
	),
	(
		select($generate | length > 0)
		| "",
		"`crate2nix generate`, which a project reruns and commits when its lockfile changes, took "
			+ ($generate | map("\(.cpu | secs) CPU seconds at the \(.lock) lockfile") | join(" and ")) + "."
	)
]
| .[]
