"""Check the bounds against schedules where the last group changes."""

import json
import runpy
import unittest
from pathlib import Path

tail = runpy.run_path(str(Path(__file__).with_name("vango-tail.py")))


def action(i, name, start, end, deps, wait=0):
    return dict(id=i, name=name, start_ns=start, end_ns=end, deps=deps, wait_ns=wait,
                kind="link" if name.startswith("link") else "compile", outcome="no_observation",
                metadata_deps=[])


class Tail(unittest.TestCase):
    def test_overlap(self):
        binary = action(0, "compiling bin `vango` of vango v1", 0, 10, [])
        binary["metadata_ns"] = 4
        reader = action(1, "reader", 4, 6, [0])
        reader["metadata_deps"] = [0]
        trace = dict(incomplete=False, actions=[
            binary, reader, action(2, "other", 10, 20, [0]),
            action(3, "link last", 25, 35, [1], wait=3),
            action(4, "link longest", 20, 33, [0]),
            action(5, "link late member", 20, 28, [2]),
        ])
        times, groups = tail["barriers"](trace, "rust2")
        self.assertEqual([groups[0][k] for k in ("M", "C", "S", "E", "wait")], [6, 20, 25, 35, 3])
        self.assertEqual(times["vango_tail"], 25e-9)
        self.assertEqual(times["zero_saving"], 2e-9)
        self.assertEqual(times["early_saving"], 7e-9)
        reader["metadata_deps"] = []
        with self.assertRaises(ValueError):
            tail["barriers"](trace, "rust2")

    def test_inline_links(self):
        units = [
            dict(name="vango", target=' vango "bin"', start=2, duration=3),
            dict(name="moq-net", target=' moq_net "lib" (test)', start=1, duration=6),
            dict(name="vango", target=' vango "bin" (test)', start=2, duration=2),
        ]
        html = "const UNIT_DATA = " + json.dumps(units) + ";"
        self.assertEqual(tail["cargo_tail"](html, "rust2"), (5, 7))
        self.assertEqual(tail["cargo_tail"](html, "moq"), (1, 7))


if __name__ == "__main__":
    unittest.main()
