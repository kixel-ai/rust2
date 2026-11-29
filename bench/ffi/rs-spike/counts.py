"""The rs.* spike's instruction counts per op from swole's metrics.json."""
import json, sys
m = json.load(open(sys.argv[1]))["samples"][0]["metrics"]
val = {k: list(v.values())[0]["value"] for k, v in m.items()}
OPS = {"c": 100000, "cpp": 100000, "python": 10000, "ts": 100000, "rust": 100000}
FILES = {"c": "export.c::c", "cpp": "export.cpp::cpp", "python": "export.py::python", "ts": "export.ts::ts", "rust": "export.rs::rust"}
RUST = {"rs:fill8": "fill8", "rs:fill32": "fill32", "rs:iter:10": "iter_10", "rs:iter:100": "iter_100", "rs:iter:10000": "iter_10000", "rs:pass:vec:100": "pass_vec_100", "rs:pass:vec:10000": "pass_vec_10000", "rs:pass:map:100": "pass_map_100", "rs:pass:map:10000": "pass_map_10000", "rs:batch": "batch_into"}
def get(lang, case):
	if lang == "rust":
		if case == "rs:batch:owned":
			k = "rs::batch_owned"
		else:
			base = case.rsplit(":", 1)[0]
			if base not in RUST:
				return None
			k = "rs::" + RUST[base]
		for key in val:
			if key.endswith("export.rs::" + k) or key.endswith("::" + k):
				return val[key]
		return None
	ops = OPS[lang]
	if case.startswith("rs:batch"):
		ops = (ops // 32) * 32
	return val.get(f"ffi/moq/bench/{FILES[lang]}::{case}")
cases = []
for t in ("8", "32"):
	cases += [f"rs:fill{t}:{w}" for w in ("copy", "handle", "bulk")]
for n in (10, 100, 10000):
	cases += [f"rs:iter:{n}:{w}" for w in ("list", "get", "bulk")]
for k in ("vec", "map"):
	for n in (100, 10000):
		cases += [f"rs:pass:{k}:{n}:{w}" for w in ("copy", "handle")]
cases += ["rs:batch:owned", "rs:batch:get", "rs:batch:bulk"]
langs = ["rust", "c", "cpp", "python", "ts"]
print("| case | Rust | C | C++ | Python | Node (wasm) |")
print("|---|---|---|---|---|---|")
for c in cases:
	cells = []
	for l in langs:
		v = get(l, c)
		ops = OPS[l] if not c.startswith("rs:batch") else (OPS[l] // 32) * 32
		cells.append("" if v is None else f"{v / ops:,.0f}" if v / ops >= 10 else f"{v / ops:.1f}")
	print(f"| `{c}` | " + " | ".join(cells) + " |")
