#!/usr/bin/env python3
"""Check sh/check-mise.py's comparison of the flake's tool versions with the mise pins."""

import importlib.util
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("check_mise", Path(__file__).with_name("check-mise.py"))
mise = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mise)


class CheckTests(unittest.TestCase):
    def setUp(self):
        # Every tool at 1.0.0, but those compared their own way.
        self.flake = {name: "1.0.0" for name in mise.PINS.keys() | mise.UNPINNED.keys()}
        self.tools = {key: "1.0.0" for key in mise.PINS.values()} | {key: "0.1.0" for key in mise.HELPERS}
        self.flake["quest-cli"] = "abc1234"
        self.tools["github:kixel-ai/quest"] = "0.37.0"
        self.tags = {"0.37.0": "abc1234"}
        self.flake["jdk"] = "21.0.13.0.2+1"
        self.tools["java"] = "temurin-21.0.13+9.0.LTS"
        for name, (flake, pin, _) in mise.DRIFTS.items():
            self.flake[name] = flake
            self.tools[mise.PINS[name]] = pin

    def errors(self):
        return mise.check(self.flake, self.tools, tagged=self.tags.get)

    def test_matching_pins_pass(self):
        self.assertEqual(self.errors(), [])

    def test_a_drifted_pin_fails(self):
        self.tools["aqua:mvdan/sh"] = "1.0.1"
        self.assertEqual(self.errors(), ["shfmt: mise.windows.toml pins aqua:mvdan/sh at 1.0.1, but the flake has 1.0.0"])

    def test_a_table_pin_compares_its_version(self):
        self.tools["http:clang"] = {"version": "1.0.1", "url": "https://example.com/clang.tar.zst"}
        self.assertEqual(self.errors(), ["clang: mise.windows.toml pins http:clang at 1.0.1, but the flake has 1.0.0"])

    def test_quest_compares_its_tags_commit(self):
        self.flake["quest-cli"] = "def5678"
        self.assertEqual(
            self.errors(),
            ["quest-cli: mise.windows.toml pins github:kixel-ai/quest at 0.37.0, but the flake has def5678"],
        )
        self.tags["0.38.0"] = "def5678"
        self.tools["github:kixel-ai/quest"] = "0.38.0"
        self.assertEqual(self.errors(), [])

    def test_build_metadata_names_only_the_download(self):
        self.tools["http:python-315"] = {"version": "1.0.0+20261201", "url": "https://example.com/python.tar.gz"}
        self.assertEqual(self.errors(), [])
        self.tools["http:python-315"] = {"version": "1.0.1+20261201", "url": "https://example.com/python.tar.gz"}
        self.assertEqual(
            self.errors(), ["python315: mise.windows.toml pins http:python-315 at 1.0.1+20261201, but the flake has 1.0.0"]
        )

    def test_the_jdk_compares_its_update(self):
        self.flake["jdk"] = "21.0.14+7"
        self.assertEqual(
            self.errors(),
            ["jdk: mise.windows.toml pins java at temurin-21.0.13+9.0.LTS, but the flake has 21.0.14+7"],
        )

    def test_a_new_flake_tool_needs_a_pin_or_a_reason(self):
        self.flake["zig"] = "0.15.0"
        self.assertEqual(
            self.errors(),
            ["zig: the flake has 0.15.0, which mise.windows.toml lacks and sh/check-mise.py excepts nowhere"],
        )

    def test_a_missing_pin_fails(self):
        del self.tools["go"]
        self.assertEqual(self.errors(), ["go: mise.windows.toml has no go for the flake's 1.0.0"])

    def test_a_dropped_flake_tool_fails_its_entry(self):
        del self.flake["nixfmt"]
        self.assertEqual(
            self.errors(), ["nixfmt: the flake's toolVersions no longer lists it; drop it from sh/check-mise.py"]
        )

    def test_a_drift_ends_when_the_flake_moves(self):
        for name, (flake, _, _) in mise.DRIFTS.items():
            self.flake[name] = flake + ".1"
            self.assertEqual(
                self.errors(), [f"{name}: the flake moved to {flake}.1; pin it and drop its drift"]
            )
            self.flake[name] = flake

    def test_a_pin_without_a_flake_tool_fails(self):
        self.tools["zig"] = "0.15.0"
        self.assertEqual(self.errors(), ["zig: mise.windows.toml pins it, but the flake has no such tool"])


if __name__ == "__main__":
    unittest.main()
