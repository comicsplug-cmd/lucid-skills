#!/usr/bin/env python3
"""Tests for the hardcoded-color checker.

Run: python tests/test_ui_design.py
"""

from __future__ import annotations

import importlib.util
import io
import json
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

HERE = Path(__file__).resolve().parent
SKILL = HERE.parent
SCRIPT = SKILL / "scripts" / "check_hardcoded_colors.py"
TOKENS = SKILL.parent / "branding" / "templates" / "tokens.example.json"


def load_module(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec and spec.loader
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


checker = load_module("hardcoded_under_test", SCRIPT)


def call(argv: list[str]) -> tuple[int, str, str]:
    out, err = io.StringIO(), io.StringIO()
    code = 0
    with redirect_stdout(out), redirect_stderr(err):
        try:
            result = checker.main(argv)
            code = 0 if result is None else int(result)
        except SystemExit as exc:
            code = 0 if exc.code is None else int(exc.code)
    return code, out.getvalue(), err.getvalue()


class HardcodedColorTests(unittest.TestCase):
    def setUp(self) -> None:
        self._tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self._tmp.name)

    def tearDown(self) -> None:
        self._tmp.cleanup()

    def write(self, name: str, content: str) -> Path:
        path = self.dir / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")
        return path

    def test_token_values_are_clean(self) -> None:
        css = self.write("a.css", ".x { color: #111827; background: #ffffff; }\n")
        code, out, err = call([str(css), "--tokens", str(TOKENS)])
        self.assertEqual(code, 0, out + err)
        self.assertIn("clean", out)

    def test_unknown_hex_is_flagged(self) -> None:
        css = self.write("a.css", ".x { color: #ff00aa; }\n")
        code, out, err = call([str(css), "--tokens", str(TOKENS)])
        self.assertEqual(code, 1)
        self.assertIn("#ff00aa", out)

    def test_var_reference_is_clean(self) -> None:
        css = self.write("a.css", ".x { color: var(--color-text-primary); }\n")
        code, _, err = call([str(css), "--tokens", str(TOKENS)])
        self.assertEqual(code, 0, err)

    def test_rgb_function_is_flagged(self) -> None:
        css = self.write("a.css", ".x { color: rgb(17, 24, 39); }\n")
        code, out, _ = call([str(css), "--tokens", str(TOKENS)])
        self.assertEqual(code, 1)
        self.assertIn("rgb", out)

    def test_allow_comment_suppresses_line(self) -> None:
        css = self.write(
            "a.css", ".logo { fill: #ff00aa; } /* token-allow: brand mark */\n"
        )
        code, _, err = call([str(css), "--tokens", str(TOKENS)])
        self.assertEqual(code, 0, err)

    def test_directory_scan_recurses_and_skips_node_modules(self) -> None:
        self.write("src/a.tsx", "const c = '#ff00aa';\n")
        self.write("node_modules/pkg/b.js", "const c = '#ff00aa';\n")
        code, out, _ = call([str(self.dir), "--tokens", str(TOKENS)])
        self.assertEqual(code, 1)
        self.assertIn("a.tsx", out)
        self.assertNotIn("node_modules", out)

    def test_non_scanned_suffix_is_ignored(self) -> None:
        self.write("notes.md", "brand color is #ff00aa\n")
        code, out, err = call([str(self.dir), "--tokens", str(TOKENS)])
        self.assertEqual(code, 0, out + err)

    def test_missing_token_file_is_an_error(self) -> None:
        css = self.write("a.css", ".x { color: #111827; }\n")
        code, _, err = call([str(css), "--tokens", str(self.dir / "nope.json")])
        self.assertEqual(code, 2)
        self.assertIn("no such token file", err)

    def test_three_digit_hex_is_normalized(self) -> None:
        # #fff normalizes to #ffffff, which is a token value, so it is not a violation.
        css = self.write("a.css", ".x { background: #fff; }\n")
        code, _, err = call([str(css), "--tokens", str(TOKENS)])
        self.assertEqual(code, 0, err)

    def test_quiet_reports_summary_only(self) -> None:
        css = self.write("a.css", ".x { color: #ff00aa; border-color: #00ff00; }\n")
        code, out, _ = call([str(css), "--tokens", str(TOKENS), "--quiet"])
        self.assertEqual(code, 1)
        self.assertNotIn("border-color", out)

    def test_token_set_includes_every_declared_color(self) -> None:
        known = checker.token_colors(TOKENS)
        data = json.loads(TOKENS.read_text(encoding="utf-8"))
        self.assertIn(data["color"]["action"]["primary"], known)
        self.assertIn(data["color"]["primitive"]["brand"]["500"], known)


if __name__ == "__main__":
    unittest.main(verbosity=2)
