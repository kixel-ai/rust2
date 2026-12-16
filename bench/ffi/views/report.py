"""Print one cell per path, in wall ns / CPU ns / instructions / allocations order."""

import json
from pathlib import Path
from statistics import median

root = Path(".tmp/views")
counts = json.loads((root / "counts.json").read_text())["samples"][0]["metrics"]


def rows(name):
    return {key: list(map(float, values)) for key, *values in
            (line.split() for line in (root / name).read_text().splitlines())}


for lang in ("c", "python"):
    rounds = [rows(f"{lang}.{i}") for i in range(1, 6)]
    allocations = rows(f"{lang}.alloc")
    print("| Binding | Input | Calls | Plain | View | Strict | Forward |")
    print("|---|---|---:|---:|---:|---:|---:|")
    for shape in ("text", "bytes", "record", "words", "pairs"):
        for n in (1, 32):
            cells = []
            for path in ("plain", "view", "strict", "forward"):
                key = f"{shape}-{path}-{n}"
                wall, cpu = map(median, zip(*(r[key] for r in rounds), strict=True))
                metric, = counts[f"bench/ffi/views/main.c::{lang}::{key}"].values()
                ins = metric["value"] / 1024
                alloc, = allocations[key]
                cells.append(f"{wall:.1f}/{cpu:.1f}/{ins:.0f}/{alloc:g}")
            print(f"| {lang} | {shape} | {n} | " + " | ".join(cells) + " |")
    print()
