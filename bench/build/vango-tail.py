"""Attribute one corpus/linker series from vango.sh --cold-pairs. Times are seconds."""

import argparse
import json
from pathlib import Path
from statistics import median


def cargo_tail(html, corpus):
    data = html.split("const UNIT_DATA = ", 1)[1]
    units, _ = json.JSONDecoder().raw_decode(data)
    target = ("vango", 'vango "bin"') if corpus == "rust2" else ("moq-net", 'moq_net "lib" (test)')
    split, = (u for u in units if (u["name"], u["target"].strip()) == target)
    start = split["start"] + (split["duration"] if corpus == "rust2" else 0)
    end = max(u["start"] + u["duration"] for u in units)
    return start, end


def barriers(trace, corpus):
    actions = trace["actions"]
    by_id = {a["id"]: a for a in actions}
    if trace["incomplete"] or len(by_id) != len(actions):
        raise ValueError("incomplete trace or duplicate action")
    c = max(a["end_ns"] for a in actions if a["kind"] != "link")
    groups = []
    for a in actions:
        if a["outcome"] != "no_observation" and not (
            a["kind"] == "script" and a["outcome"] == "trace_unavailable"
        ):
            raise ValueError(f"unexpected cold outcome for {a['name']}")
        releases = [
            by_id[i]["metadata_ns" if i in a["metadata_deps"] else "end_ns"]
            for i in a["deps"]
        ]
        s, e, wait = a["start_ns"], a["end_ns"], a["wait_ns"]
        if max(releases, default=0) > s or not 0 <= wait <= e - s:
            raise ValueError(f"invalid action timing for {a['name']}")
        if a["kind"] == "link":
            if s < c or a["metadata_deps"]:
                raise ValueError("expected full member outputs and a compile barrier")
            m = max(releases)
            groups.append(dict(name=a["name"], members=a["deps"], M=m, C=c, S=s, E=e,
                               D=e - s, barrier=c - m, preparation=s - c, wait=wait))

    # Keep waits inside D. The latest finish can change under either bound.
    last = max(groups, key=lambda g: g["E"])
    end = last["E"]
    zero = c + max(g["D"] for g in groups)
    early = max(c, max(g["M"] + g["D"] for g in groups))
    prefix = "compiling bin `vango` of vango " if corpus == "rust2" else "compiling test `moq_net` of moq-net "
    unit, = (a for a in actions if a["name"].startswith(prefix))
    split = unit["end_ns" if corpus == "rust2" else "start_ns"]
    times = dict(vango_split=split, vango_tail=end - split, final_phase=end - c,
                 barrier=last["barrier"], preparation=last["preparation"], wait=last["wait"],
                 zero_tail=zero - split, early_tail=early - split,
                 zero_saving=end - zero, early_saving=end - early)
    return {k: v / 1e9 for k, v in times.items()}, groups


def command(path):
    data = json.loads(path.read_text())
    run, = data["results"]
    sample, = run["measurements"]
    return data["metadata"]["start_time"], sample["time_wall_clock"]["value"]


def series(args):
    rows = []
    for directory in args.directories:
        batch = directory.name if args.vango_only else directory.parent.name
        traces = list(directory.glob("cold-*.json"))
        if not traces:
            raise ValueError(f"no traces in {directory}")
        for n in range(1, len(traces) + 1):
            trace = json.loads((directory / f"cold-{n}.json").read_text())
            times, groups = barriers(trace, args.corpus)
            v_start, v = command(directory / f"vango {n}.json")
            times.update(vango_wall=v, vango_overhead=v - times["vango_split"] - times["vango_tail"])
            order = ["vango"]
            if not args.vango_only:
                start, end = cargo_tail((directory / f"cargo-{n}.html").read_text(), args.corpus)
                c_start, c = command(directory / f"cargo {n}.json")
                times.update(cargo_wall=c, cargo_split=start, cargo_tail=end - start, cargo_overhead=c - end,
                             difference=v - c, ratio=v / c, split_gap=times["vango_split"] - start,
                             tail_gap=times["vango_tail"] - (end - start),
                             required_lead=v - times["vango_split"] - (c - start))
                if v_start == c_start or (v_start < c_start) != (n % 2 == 1):
                    raise ValueError(f"unexpected run order in {directory}, pair {n}")
                order = ["vango", "cargo"] if v_start < c_start else ["cargo", "vango"]
                times["zero_gap"] = v - c - times["zero_saving"]
                times["early_gap"] = v - c - times["early_saving"]
            if args.count:
                for unit in ("cpu", "giga"):
                    for task in ("cargo", "vango", "daemon"):
                        value = float((directory / f"{task} {n}.{unit}").read_text())
                        times[f"{task}_{unit}"] = value
                    times[f"total_vango_{unit}"] = times[f"vango_{unit}"] + times[f"daemon_{unit}"]
            rows.append(dict(batch=batch, round=n, order=order, metrics=times, groups_ns=groups))
    summary = {}
    for key in rows[0]["metrics"]:
        values = [r["metrics"][key] for r in rows]
        summary[key] = [median(values), min(values), max(values)]
    return dict(runs=rows, median_min_max=summary)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("corpus", choices=["rust2", "moq"])
    parser.add_argument("directories", type=Path, nargs="+", help="consecutive batches in run order")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--count", action="store_true", help="include CPU seconds and billions of instructions")
    mode.add_argument("--vango-only", action="store_true", help="diagnostic runs without Cargo")
    print(json.dumps(series(parser.parse_args()), indent=2))
