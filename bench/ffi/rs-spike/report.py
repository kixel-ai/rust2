"""The rs.* spike's tables: the median over rounds of each rs:* case per language, CPU ns."""
import collections, statistics, sys

LANGS = ["rust", "c", "cpp", "kotlin", "python", "swift", "go", "dart", "csharp", "ts-node", "ts-addon", "ts-chromium", "ts-firefox", "react-native"]
NAMES = {"rust": "Rust", "c": "C", "cpp": "C++", "kotlin": "Kotlin", "python": "Python", "swift": "Swift", "go": "Go", "dart": "Dart", "csharp": "C#", "ts-node": "Node (wasm)", "ts-addon": "Node-API", "ts-chromium": "Chromium", "ts-firefox": "Firefox", "react-native": "Hermes"}
col = 4 if len(sys.argv) < 3 or sys.argv[2] == "cpu" else 3
rounds = collections.defaultdict(list)
loads = collections.defaultdict(list)
for line in open(sys.argv[1]):
	f = line.rstrip("\n").split("\t")
	if not f[2].startswith("rs:"):
		continue
	rounds[(f[0], f[2])].append(float(f[col]))
	loads[f[0]].append(float(f[5]))
med = {k: statistics.median(v) for k, v in rounds.items()}
langs = [l for l in LANGS if any(k[0] == l for k in med)]

def fmt(x):
	if x != x:
		return "NaN"
	return f"{x:,.0f}" if x >= 100 else f"{x:.1f}" if x >= 10 else f"{x:.2f}"

def row(label, case, rust=None):
	cells = []
	for l in langs:
		c = rust if l == "rust" and rust else case
		cells.append(fmt(med[(l, c)]) if (l, c) in med else "")
	print(f"| {label} | " + " | ".join(cells) + " |")

def head(title):
	print(f"\n### {title}\n")
	print("| case | " + " | ".join(NAMES[l] for l in langs) + " |")
	print("|---|" + "---|" * len(langs))

head("Sync fill of 100 items into a reused buffer (ns per call)")
for t in ("8", "32"):
	w = "u8" if t == "8" else "u32"
	row(f"`&mut Vec<{w}>` copied in, written back", f"rs:fill{t}:copy", f"rs:fill{t}:rust")
	row(f"handle fill, one `get(0)`", f"rs:fill{t}:handle", f"rs:fill{t}:rust")
	row(f"handle fill, bulk `to_vec()`", f"rs:fill{t}:bulk", f"rs:fill{t}:rust")
head("Host iteration over N words made in Rust (ns per element)")
for n in (10, 100, 10000):
	row(f"N={n}: native list", f"rs:iter:{n}:list", f"rs:iter:{n}:rust")
	row(f"N={n}: handle, `get(i)` per element", f"rs:iter:{n}:get", f"rs:iter:{n}:rust")
	row(f"N={n}: handle, bulk `to_vec()`", f"rs:iter:{n}:bulk", f"rs:iter:{n}:rust")
head("Rust-to-Rust pass-through a() -> b(&mut) -> c(owned) (ns per element)")
for kind, ty in (("vec", "`Vec<u32>`"), ("map", "`BTreeMap<u32, u32>`")):
	for n in (100, 10000):
		row(f"{ty} N={n}: copied", f"rs:pass:{kind}:{n}:copy", f"rs:pass:{kind}:{n}:rust")
		row(f"{ty} N={n}: handle", f"rs:pass:{kind}:{n}:handle", f"rs:pass:{kind}:{n}:rust")
head("Async batch read of 32 ready 100 B frames (ns per frame)")
row("owned `Vec` returned per call", "rs:batch:owned")
row("reused `rs.Vec` handle, per-frame `timestamp(i)` + `payload(i)`", "rs:batch:get", "rs:batch:rust")
row("reused `rs.Vec` handle, bulk `to_vec()`", "rs:batch:bulk", "rs:batch:rust")
print("\nMedian load: " + ", ".join(f"{NAMES[l]} {statistics.median(loads[l]):.0f}" for l in langs))
