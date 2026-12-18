"""Time a real integration test through Vango, including the rest of its test graph."""

import json
import re
import resource
import subprocess
import sys
import time
from pathlib import Path

bench = Path(__file__).resolve().parent
vango, corpus, runs = sys.argv[1:]
spec = json.loads(corpus)
target = Path("target/vango")
test = "goaway_send_receive_all_versions"


def cpu():
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    return usage.ru_utime + usage.ru_stime


for mode in ("sync", "async"):
    source, line = spec[mode]
    path = Path(source)
    original = path.read_text()
    try:
        for i in range(int(runs) + 1):
            subprocess.run([bench / "edit.sh", path, line], check=True)
            (marker,) = re.findall(r"rust2 bench edit \d+", path.read_text())
            log = Path(f"../{mode}.{i}.verdict")
            with log.open("w") as out:
                start, used = time.monotonic(), cpu()
                subprocess.run(
                    [
                        vango, "test", "--no-clippy", "-v", "--no-cache", "-p", "moq-net",
                        "--features", "async", test, "--", "--nocapture",
                    ],
                    stdout=out,
                    stderr=subprocess.STDOUT,
                    check=True,
                )
            wall, used = time.monotonic() - start, cpu() - used
            text = log.read_text()
            (binary,) = re.findall(r"Running tests/integration/main.rs \((.+)\)", text)
            exe = Path(binary)
            output = text.split(f"Running tests/integration/main.rs ({binary})")[1].split("     Running ")[0]
            markers = set(re.findall(r"^rust2 bench edit \d+$", output, re.MULTILINE))
            if markers != {marker} or f"test goaway::{test} ... ok" not in output:
                sys.exit(f"missing verdict or stale marker in {log}")
            if i == 0:
                continue

            actions = json.loads((target / ".explain/test-test.json").read_text())["actions"]
            builds = [a for a in actions if a["kind"] in ("compile", "link") and a["cpu_ns"]]
            (lib,) = [a for a in builds if a["name"].startswith("compiling lib `moq_net`")]
            splices = re.findall(r"Spliced \d+ into (.+?): [1-9]\d* functions redirected, .*? in (\S+)", text)
            if mode == "sync":
                if not (
                    lib["spliced"]
                    and "Recompiled moq_net in" in text
                    and exe.name in dict(splices)
                    and "independent test build" in text
                ):
                    sys.exit(f"expected whole-unit splice and independent unit tests in {log}")
            elif (
                lib["spliced"]
                or splices
                or "edited the function `closed`, which is an `async fn`" not in text
                or "Ran compiling test `integration`" not in text
            ):
                sys.exit(f"expected async rebuild in {log}")

            result = {
                "mode": mode,
                "trial": i,
                "bytes": exe.stat().st_size,
                "splices": splices,
                "lib_cpu": lib["cpu_ns"] / 1e9,
                "lib_wall": (lib["end_ns"] - lib["start_ns"]) / 1e9,
                "build_cpu": sum(a["cpu_ns"] for a in builds) / 1e9,
                "build_wall": (max(a["end_ns"] for a in builds) - min(a["start_ns"] for a in builds)) / 1e9,
                "actions": [a["name"] for a in builds],
                "cpu": used,
                "wall": wall,
            }
            print(json.dumps(result), flush=True)
    finally:
        path.write_text(original)
