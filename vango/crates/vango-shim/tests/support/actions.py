"""Show the stored action and input deltas when a replay misses."""

import json
import sqlite3
import sys
from pathlib import Path


def digest(value):
    return bytes(value).hex() if value is not None else "missing"


db = sqlite3.connect(Path(sys.argv[1]).as_uri() + "?mode=ro", uri=True)
previous = {}
for (record,) in db.execute("SELECT record FROM actions ORDER BY created"):
    action = json.loads(record)
    outputs = [output["artifact"] for output in action["outputs"]]
    name = "build script run" if "BuildDirectives" in outputs else ", ".join(
        sorted(output["File"] for output in outputs if isinstance(output, dict))
    )
    observation = action["observation"]
    print(name, "action", digest(action["key"]), "invocation", digest(observation["invocation"]))
    inputs = observation["inputs"]
    old = previous.get(name)
    if old is not None:
        for key in sorted(old.keys() | inputs.keys()):
            if old.get(key) != inputs.get(key):
                print(f"  {key!r}: {digest(old.get(key))} -> {digest(inputs.get(key))}")
    previous[name] = inputs
