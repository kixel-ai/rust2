#!/usr/bin/env python3
"""Check bench/build/mono_bank.py banks drop glue, and that prune keeps the bank's manifest to what its
surviving lines name."""

import contextlib
import io
import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import mono_bank  # noqa: E402

CELL = "MONO_ITEM fn std::ptr::drop_glue::<std::vec::Vec<bytes::Bytes>> - shim(Some(std::vec::Vec<bytes::Bytes>))"
LOCAL = "MONO_ITEM fn std::ptr::drop_glue::<moq::Frame> - shim(Some(moq::Frame))"


def run(*args):
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        sys.argv = ["mono_bank.py", *args]
        mono_bank.main()
    return out.getvalue().split()


class MonoBankTests(unittest.TestCase):
    def setUp(self):
        self.dir = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.dir)
        unit = self.dir / "census" / "moq-1"
        unit.mkdir(parents=True)
        (unit / "unit.json").write_text(json.dumps({"package": "moq", "crate": "moq", "types": ["lib"]}))
        (unit / "items").write_text(
            f"{CELL} @@ moq.0[External]\n{LOCAL} @@ moq.0[External]\n"
            "MONO_ITEM fn bytes::Bytes::len @@ moq.0[External]\n"
            "MONO_ITEM fn bytesize::ByteSize::b @@ moq.0[External]\n"
        )
        (self.dir / "workspace.txt").write_text("moq\n")
        (self.dir / "tree.txt").write_text(
            "moq|moq v0.1.0 (/w/moq)|\nbytes|bytes v1.9.0|default,std\nbytesize|bytesize v2.0.0|\n"
        )
        self.bank = self.dir / "bank"
        self.counts = run(*(str(self.dir / f) for f in ("census", "workspace.txt", "tree.txt", "bank")))
        self.lib = self.bank / "src" / "lib.rs"

    def test_banks_drop_glue_of_third_party_types(self):
        source = self.lib.read_text()
        self.assertIn("std::ptr::drop_in_place::<std::vec::Vec<bytes::Bytes>>", source)
        self.assertNotIn("moq::Frame", source)
        self.assertEqual(self.counts, ["3", "3"])

    def test_prune_drops_dependencies_no_surviving_line_names(self):
        number = next(i for i, line in enumerate(self.lib.read_text().splitlines(), 1) if "bytesize" in line)
        messages = self.dir / "messages.json"
        span = {"file_name": "rs/mono-bank/src/lib.rs", "line_start": number}
        messages.write_text(json.dumps({"reason": "compiler-message",
            "message": {"level": "error", "spans": [span], "rendered": "e"}}) + "\n")
        self.assertEqual(run("prune", str(self.lib), str(messages)), ["1"])
        manifest = (self.bank / "Cargo.toml").read_text()
        self.assertIn("bytes = ", manifest)
        self.assertNotIn("bytesize", manifest)
        members = self.dir / "members.txt"
        members.write_text("moq|moq\nmoq|bytes\nrelay|bytes\n")
        self.assertEqual(run("blast", str(self.bank / "Cargo.toml"), str(members)), ["1", "2", "2.0", "0"])

    def test_prune_fails_when_no_error_points_at_the_bank(self):
        messages = self.dir / "messages.json"
        messages.write_text(json.dumps({"reason": "compiler-message",
            "message": {"level": "error", "spans": [], "rendered": "linker failed"}}) + "\n")
        with self.assertRaises(SystemExit):
            run("prune", str(self.lib), str(messages))


if __name__ == "__main__":
    unittest.main()
