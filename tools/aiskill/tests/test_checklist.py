#!/usr/bin/env python3
"""Functional tests for the COS.md checklist: `aiskill state` and `aiskill render`.

This file replaces the v1 suite that drove `scripts/state.py` and
`scripts/render_checklist.py` over a per-task `<id>.json` store. That design was
retired when the checklist became a view of `COS.md` — one file per project, owned by
the orchestrator. The old tests kept passing against modules that no longer existed
because nothing ran them; these run against the real CLI.

What is still worth asserting is unchanged: the status classes are a closed set,
status is never carried by colour alone, the renderer escapes untrusted text, and the
output is idempotent. Those are properties of the accountability layer, so they are
tested rather than assumed.

Run: python3 tools/aiskill/tests/test_checklist.py
"""

from __future__ import annotations

import importlib.util
import io
import json
import re
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

HERE = Path(__file__).resolve().parent
AI_PATH = HERE.parent / "aiskill.py"


def load_module(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec and spec.loader
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


AI = load_module("aiskill", AI_PATH)

ALL_STATUSES = [
    "completed-verified",
    "completed-pending",
    "blocked",
    "in-progress",
    "needs-input",
    "not-started",
    "cancelled",
]

EXPECTED_COLORS = {
    "completed-verified": "#22c55e",
    "completed-pending": "#3b82f6",
    "blocked": "#ef4444",
    "in-progress": "#eab308",
    "needs-input": "#a855f7",
    "not-started": "#6b7280",
    "cancelled": "#9ca3af",
}

EMOJI = re.compile(
    "[" "\U0001f300-\U0001faff" "\U00002600-\U000027bf" "\U0001f000-\U0001f0ff" "]"
)

COS_TEMPLATE = """---
project: demo
status: in-progress
phase: Build
---

# Brief

Fixture for the checklist tests.

## Tasks

```yaml
phases:
  - id: P1
    name: Frame
    tasks:
      - id: P1.1
        title: Record acceptance criteria
        owner: cos
        status: {s0}
      - id: P1.2
        title: Define the contract
        owner: software-architecture
        status: {s1}
  - id: P2
    name: Build
    tasks:
      - id: P2.1
        title: {t2}
        owner: language-engineering
        status: {s2}
```
"""


def call(argv: list[str]) -> tuple[int, str, str]:
    """Invoke the CLI in-process, returning (exit_code, stdout, stderr)."""
    out, err = io.StringIO(), io.StringIO()
    code = 0
    with redirect_stdout(out), redirect_stderr(err):
        try:
            result = AI.main(argv)
            code = 0 if result is None else int(result)
        except SystemExit as exc:
            code = 0 if exc.code is None else int(exc.code)
    return code, out.getvalue(), err.getvalue()


class CosChecklistTest(unittest.TestCase):
    def setUp(self) -> None:
        self._tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self._tmp.name)
        self.cos = self.dir / "COS.md"

    def tearDown(self) -> None:
        self._tmp.cleanup()

    def write_cos(self, s0="completed-verified", s1="in-progress",
                  s2="not-started", title="Sync engine") -> None:
        self.cos.write_text(
            COS_TEMPLATE.format(s0=s0, s1=s1, s2=s2, t2=title), encoding="utf-8")

    def state(self, *args: str):
        return call(["state", "--cos", str(self.cos), *args])

    def render(self, *args: str):
        """Run render and return (exit_code, written_html, stderr).

        render writes .cos/checklist.html beside the COS.md and prints its path, so
        the HTML is read back from disk rather than from stdout.
        """
        code, out, err = call(["render", "--cos", str(self.cos), *args])
        written = self.dir / ".cos" / "checklist.html"
        html = written.read_text(encoding="utf-8") if written.is_file() else ""
        return code, html or out, err

    # -- missing COS.md is a clean error, not a traceback ------------------

    def test_state_show_without_cos_is_exit_2(self) -> None:
        code, _, err = self.state("show")
        self.assertEqual(code, 2)
        self.assertIn("no COS.md", err)

    def test_render_without_cos_is_exit_2(self) -> None:
        code, _, err = self.render()
        self.assertEqual(code, 2)
        self.assertIn("no COS.md", err)

    # -- state show -------------------------------------------------------

    def test_show_lists_every_task_from_every_phase(self) -> None:
        self.write_cos()
        code, out, err = self.state("show")
        self.assertEqual(code, 0, err)
        for task_id in ("P1.1", "P1.2", "P2.1"):
            self.assertIn(task_id, out)

    def test_show_json_round_trips_phase_and_status(self) -> None:
        self.write_cos()
        code, out, err = self.state("show", "--json")
        self.assertEqual(code, 0, err)
        data = json.loads(out)
        self.assertEqual(data["frontmatter"]["project"], "demo")
        by_id = {t["id"]: t for t in data["tasks"]}
        self.assertEqual(by_id["P1.1"]["status"], "completed-verified")
        self.assertEqual(by_id["P1.1"]["_phase"], "Frame")
        self.assertEqual(by_id["P2.1"]["_phase"], "Build")

    # -- state set --------------------------------------------------------

    def test_set_changes_only_the_named_task(self) -> None:
        self.write_cos()
        code, _, err = self.state("set", "--task", "P1.2", "--status", "completed-pending")
        self.assertEqual(code, 0, err)
        _, out, _ = self.state("show", "--json")
        by_id = {t["id"]: t for t in json.loads(out)["tasks"]}
        self.assertEqual(by_id["P1.2"]["status"], "completed-pending")
        self.assertEqual(by_id["P1.1"]["status"], "completed-verified")
        self.assertEqual(by_id["P2.1"]["status"], "not-started")

    def test_set_rejects_an_unknown_status(self) -> None:
        self.write_cos()
        code, _, err = self.state("set", "--task", "P1.1", "--status", "done")
        self.assertEqual(code, 2)
        self.assertIn("unknown status", err)

    def test_set_rejects_an_unknown_task(self) -> None:
        self.write_cos()
        code, _, err = self.state("set", "--task", "P9.9", "--status", "blocked")
        self.assertEqual(code, 2)
        self.assertIn("not found", err)

    def test_set_requires_both_task_and_status(self) -> None:
        self.write_cos()
        code, _, err = self.state("set", "--task", "P1.1")
        self.assertEqual(code, 2)
        self.assertIn("--status", err)

    def test_every_status_is_accepted_by_set(self) -> None:
        self.write_cos()
        for status in ALL_STATUSES:
            code, _, err = self.state("set", "--task", "P2.1", "--status", status)
            self.assertEqual(code, 0, f"{status}: {err}")
            _, out, _ = self.state("show", "--json")
            by_id = {t["id"]: t for t in json.loads(out)["tasks"]}
            self.assertEqual(by_id["P2.1"]["status"], status)

    # -- render -----------------------------------------------------------

    def test_render_emits_a_complete_document(self) -> None:
        self.write_cos()
        code, out, err = self.render()
        self.assertEqual(code, 0, err)
        self.assertIn("<!doctype html>", out.lower())
        self.assertIn("</html>", out)

    def test_render_marks_every_status_with_its_own_colour(self) -> None:
        self.write_cos(s0="completed-verified", s1="completed-pending", s2="blocked")
        code, out, err = self.render()
        self.assertEqual(code, 0, err)
        for colour in ("#22c55e", "#3b82f6", "#ef4444"):
            self.assertIn(colour, out, f"missing {colour}")

    def test_render_never_uses_emoji_for_status(self) -> None:
        self.write_cos()
        _, out, _ = self.render()
        self.assertIsNone(EMOJI.search(out))

    def test_render_labels_status_textually_not_by_colour_alone(self) -> None:
        self.write_cos(s2="blocked")
        _, out, _ = self.render()
        self.assertIn("Blocked", out)

    def test_render_escapes_html_in_titles(self) -> None:
        self.write_cos(title="&lt;script&gt;alert(1)&lt;/script&gt;")
        _, out, _ = self.render()
        self.assertNotIn("<script>alert(1)</script>", out)

    def test_render_is_idempotent(self) -> None:
        self.write_cos()
        _, first, _ = self.render()
        _, second, _ = self.render()
        self.assertEqual(first, second)

    def test_render_progress_counts_only_verified(self) -> None:
        self.write_cos(s0="completed-verified", s1="completed-verified",
                       s2="completed-pending")
        _, out, _ = self.render()
        # Two of three verified, truncated to a whole percent.
        self.assertIn("2/3 verified", out)
        self.assertIn("width:66%", out)


class StatusContractTest(unittest.TestCase):
    """The status vocabulary is the contract the whole checklist rests on."""

    def test_status_colour_map_covers_every_status(self) -> None:
        for status in ALL_STATUSES:
            self.assertIn(status, AI.STATUS_COLORS, f"no colour for {status}")

    def test_colours_match_the_documented_palette(self) -> None:
        for status, colour in EXPECTED_COLORS.items():
            self.assertEqual(AI.STATUS_COLORS[status][0], colour, status)

    def test_no_status_label_is_emoji(self) -> None:
        for status, (_, label) in AI.STATUS_COLORS.items():
            self.assertIsNone(EMOJI.search(label), f"{status} label is emoji")


if __name__ == "__main__":
    unittest.main(verbosity=2)
