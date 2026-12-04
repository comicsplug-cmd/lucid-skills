#!/usr/bin/env python3
"""Tests for the review-scope classifier.

Run: python tests/test_review_scope.py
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
SCRIPT = HERE.parent / "scripts" / "review_scope.py"


def load_module(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec and spec.loader
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


review = load_module("review_scope_under_test", SCRIPT)


def call(argv: list[str]) -> tuple[int, str, str]:
    out, err = io.StringIO(), io.StringIO()
    code = 0
    with redirect_stdout(out), redirect_stderr(err):
        try:
            result = review.main(argv)
            code = 0 if result is None else int(result)
        except SystemExit as exc:
            code = 0 if exc.code is None else int(exc.code)
    return code, out.getvalue(), err.getvalue()


class ClassifyTests(unittest.TestCase):
    def test_auth_file_is_high(self) -> None:
        risk, _ = review.classify("src/auth/login.rs")
        self.assertEqual(risk, "high")

    def test_migration_is_high(self) -> None:
        self.assertEqual(review.classify("db/migrations/0007_add_index.sql")[0], "high")

    def test_terraform_is_high(self) -> None:
        self.assertEqual(review.classify("infra/main.tf")[0], "high")

    def test_test_file_is_low_even_under_auth(self) -> None:
        # Tests of risky code are cheap to review; the ordering rule must win.
        self.assertEqual(review.classify("tests/auth/login_test.rs")[0], "low")

    def test_markdown_is_low(self) -> None:
        self.assertEqual(review.classify("docs/security.md")[0], "low")

    def test_api_layer_is_medium(self) -> None:
        self.assertEqual(review.classify("src/api/user.ts")[0], "medium")

    def test_unknown_source_is_medium(self) -> None:
        self.assertEqual(review.classify("src/widget.kt")[0], "medium")

    def test_reason_is_always_present(self) -> None:
        for path in ("a.rs", "auth/x.rs", "docs/x.md", "x.tf"):
            _, reason = review.classify(path)
            self.assertTrue(reason)


class DiffstatTests(unittest.TestCase):
    def test_parses_paths_and_counts(self) -> None:
        lines = [
            " src/auth/login.rs   | 42 +++++++++-----",
            " src/ui/Button.tsx   |  8 ++--",
            " 2 files changed, 30 insertions(+), 20 deletions(-)",
        ]
        parsed = review.parse_diffstat(lines)
        self.assertEqual(parsed, [("src/auth/login.rs", 42), ("src/ui/Button.tsx", 8)])

    def test_ignores_summary_lines(self) -> None:
        parsed = review.parse_diffstat([" 3 files changed, 10 insertions(+)"])
        self.assertEqual(parsed, [])


class CliTests(unittest.TestCase):
    def setUp(self) -> None:
        self._tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self._tmp.name)

    def tearDown(self) -> None:
        self._tmp.cleanup()

    def test_high_risk_recommends_deep(self) -> None:
        code, out, err = call(["--files", "src/auth/login.rs", "src/ui/Button.tsx"])
        self.assertEqual(code, 0, err)
        self.assertIn("recommended depth: deep", out)
        self.assertIn("high-risk", out)

    def test_large_change_recommends_split(self) -> None:
        stat = self.dir / "stat.txt"
        rows = [f" src/file{i}.ts | 60 +++" for i in range(10)]
        stat.write_text("\n".join(rows) + "\n", encoding="utf-8")
        code, out, _ = call(["--diffstat", str(stat)])
        self.assertEqual(code, 0)
        self.assertIn("recommended depth: split", out)
        self.assertIn("400-line threshold", out)

    def test_light_change_recommends_light(self) -> None:
        code, out, _ = call(["--files", "docs/readme.md"])
        self.assertEqual(code, 0)
        self.assertIn("recommended depth: light", out)

    def test_json_output_is_parseable(self) -> None:
        code, out, _ = call(["--files", "src/auth/x.rs", "--json"])
        self.assertEqual(code, 0)
        payload = json.loads(out)
        self.assertEqual(payload["summary"]["depth"], "deep")
        self.assertEqual(payload["summary"]["counts"]["high"], 1)

    def test_high_risk_sorts_first(self) -> None:
        code, out, _ = call(["--files", "src/widget.kt", "src/auth/x.rs"])
        self.assertEqual(code, 0)
        self.assertLess(out.index("src/auth/x.rs"), out.index("src/widget.kt"))

    def test_no_input_is_an_error(self) -> None:
        code, _, err = call([])
        self.assertEqual(code, 2)
        self.assertIn("no files given", err)

    def test_missing_diffstat_file_is_an_error(self) -> None:
        code, _, err = call(["--diffstat", str(self.dir / "nope.txt")])
        self.assertEqual(code, 2)
        self.assertIn("cannot read", err)


if __name__ == "__main__":
    unittest.main(verbosity=2)
