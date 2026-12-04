#!/usr/bin/env python3
"""Functional tests for the execution checklist state CLI and HTML renderer.

The modules are imported directly rather than shelled out to, because process
startup dominates the runtime on Windows and would make the suite slow enough
that people stop running it.

Run: python tests/test_checklist.py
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
SCRIPTS = HERE.parent / "scripts"


def load_module(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec and spec.loader
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


STATE = load_module("pe_state", SCRIPTS / "state.py")
RENDER = load_module("pe_render", SCRIPTS / "render_checklist.py")

ALL_STATUSES = [
    "completed-verified",
    "completed-pending",
    "blocked",
    "in-progress",
    "needs-input",
    "not-started",
]

EXPECTED_COLORS = {
    "--green": "#22c55e",
    "--blue": "#3b82f6",
    "--red": "#ef4444",
    "--yellow": "#eab308",
    "--purple": "#a855f7",
    "--gray": "#6b7280",
}

EMOJI = re.compile(
    "[" "\U0001f300-\U0001faff" "\U00002600-\U000027bf" "\U0001f000-\U0001f0ff" "]"
)


def call(module, argv: list[str]) -> tuple[int, str, str]:
    """Invoke a CLI main() in-process, returning (exit_code, stdout, stderr)."""
    out, err = io.StringIO(), io.StringIO()
    code = 0
    with redirect_stdout(out), redirect_stderr(err):
        try:
            result = module.main(argv)
            code = 0 if result is None else int(result)
        except SystemExit as exc:  # the CLIs fail via SystemExit
            code = 0 if exc.code is None else int(exc.code)
    return code, out.getvalue(), err.getvalue()


class ChecklistTestCase(unittest.TestCase):
    def setUp(self) -> None:
        self._tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self._tmp.name)

    def tearDown(self) -> None:
        self._tmp.cleanup()

    # -- helpers -------------------------------------------------------

    def state(self, *args: str) -> tuple[int, str, str]:
        return call(STATE, ["--dir", str(self.dir), *args])

    def render(self, *args: str) -> tuple[int, str, str]:
        return call(RENDER, ["--dir", str(self.dir), "--task-id", "t1", *args])

    def read_state(self, task_id: str = "t1") -> dict:
        return json.loads((self.dir / f"{task_id}.json").read_text(encoding="utf-8"))

    def read_html(self, task_id: str = "t1") -> str:
        return (self.dir / f"{task_id}.html").read_text(encoding="utf-8")

    def seed(self) -> None:
        code, _, err = self.state(
            "init", "--task-id", "t1", "--title", "Test task",
            "--objective", "exercise the renderer", "--approval", "routine",
        )
        self.assertEqual(code, 0, err)
        for index, status in enumerate(ALL_STATUSES, start=1):
            code, _, err = self.state(
                "add", "--task-id", "t1", "--phase", "Phase A",
                "--item", f"task {index}", "--accepts", f"criterion {index}",
                "--status", status,
            )
            self.assertEqual(code, 0, err)
        self.state(
            "set", "--task-id", "t1", "--item", "P1.1",
            "--evidence", "command exited 0",
        )

    # -- state ---------------------------------------------------------

    def test_init_creates_valid_json(self) -> None:
        self.seed()
        data = self.read_state()
        self.assertEqual(data["task_id"], "t1")
        self.assertEqual(data["approval"], "routine")
        self.assertEqual(len(data["phases"]), 1)
        self.assertEqual(len(data["phases"][0]["tasks"]), 6)

    def test_task_ids_are_generated_sequentially(self) -> None:
        self.seed()
        ids = [task["id"] for task in self.read_state()["phases"][0]["tasks"]]
        self.assertEqual(ids, [f"P1.{n}" for n in range(1, 7)])

    def test_set_updates_status_and_evidence(self) -> None:
        self.seed()
        code, _, err = self.state(
            "set", "--task-id", "t1", "--item", "P1.3",
            "--status", "completed-pending", "--evidence", "unit test added",
        )
        self.assertEqual(code, 0, err)
        task = self.read_state()["phases"][0]["tasks"][2]
        self.assertEqual(task["status"], "completed-pending")
        self.assertEqual(task["evidence"], "unit test added")

    def test_unknown_task_id_is_rejected(self) -> None:
        self.seed()
        code, _, err = self.state("set", "--task-id", "t1", "--item", "P9.9", "--status", "blocked")
        self.assertEqual(code, 2)
        self.assertIn("no task", err)

    def test_path_traversal_task_id_is_rejected(self) -> None:
        code, _, err = self.state("init", "--task-id", "../../etc/passwd", "--title", "x")
        self.assertEqual(code, 2)
        self.assertIn("invalid task id", err)

    def test_duplicate_task_id_is_rejected(self) -> None:
        self.seed()
        code, _, err = self.state(
            "add", "--task-id", "t1", "--phase", "Phase A", "--item", "clash", "--id", "P1.1",
        )
        self.assertEqual(code, 2)
        self.assertIn("already exists", err)

    def test_add_creates_phase_on_demand(self) -> None:
        self.state("init", "--task-id", "t1", "--title", "T")
        self.state("add", "--task-id", "t1", "--phase", "Second", "--item", "x")
        phases = self.read_state()["phases"]
        self.assertEqual([p["name"] for p in phases], ["Second"])
        self.assertEqual(phases[0]["id"], "P1")

    def test_state_writes_are_atomic_leaving_no_temp_files(self) -> None:
        self.seed()
        leftovers = list(self.dir.glob("*.tmp"))
        self.assertEqual(leftovers, [])

    # -- renderer ------------------------------------------------------

    def test_all_six_status_classes_render(self) -> None:
        self.seed()
        code, _, err = self.render()
        self.assertEqual(code, 0, err)
        html = self.read_html()
        for status in ALL_STATUSES:
            self.assertIn(f'class="task {status}"', html, f"missing class for {status}")

    def test_all_six_colors_present(self) -> None:
        self.seed()
        self.render()
        html = self.read_html()
        for var, hex_value in EXPECTED_COLORS.items():
            self.assertIn(f"{var}: {hex_value};", html, f"missing {var}")

    def test_status_is_never_emoji(self) -> None:
        self.seed()
        self.render()
        self.assertIsNone(EMOJI.search(self.read_html()), "emoji found in checklist output")

    def test_status_labels_are_textual(self) -> None:
        self.seed()
        self.render()
        html = self.read_html()
        for label in [
            "Completed · Verified", "Completed · Pending", "Blocked",
            "In Progress", "Needs Input", "Not Started",
        ]:
            self.assertIn(label, html, f"missing label {label}")

    def test_document_has_doctype_and_closes(self) -> None:
        self.seed()
        self.render()
        html = self.read_html()
        self.assertTrue(html.startswith("<!DOCTYPE html>"))
        self.assertTrue(html.rstrip().endswith("</html>"))

    def test_fragment_omits_document_shell(self) -> None:
        self.seed()
        code, out, err = self.render("--fragment")
        self.assertEqual(code, 0, err)
        self.assertNotIn("<!DOCTYPE", out)
        self.assertNotIn("<html", out)
        self.assertIn('class="task', out)
        self.assertIn("<style>", out, "fragment must carry its own styles")

    def test_unknown_status_in_state_is_rejected(self) -> None:
        self.seed()
        path = self.dir / "t1.json"
        data = json.loads(path.read_text(encoding="utf-8"))
        data["phases"][0]["tasks"][0]["status"] = "done-ish"
        path.write_text(json.dumps(data), encoding="utf-8")
        code, _, err = self.render()
        self.assertEqual(code, 2)
        self.assertIn("unknown status", err)

    def test_verified_without_evidence_warns(self) -> None:
        self.seed()
        self.state("set", "--task-id", "t1", "--item", "P1.1", "--evidence", "")
        code, _, err = self.render()
        self.assertEqual(code, 0)
        self.assertIn("completed-verified with no evidence", err)

    def test_missing_state_file_is_an_error(self) -> None:
        code, _, err = call(RENDER, ["--dir", str(self.dir), "--task-id", "absent"])
        self.assertEqual(code, 2)
        self.assertIn("not found", err)

    def test_html_escapes_task_titles(self) -> None:
        self.state("init", "--task-id", "x", "--title", "X")
        self.state("add", "--task-id", "x", "--phase", "P", "--item", "<script>alert(1)</script>")
        code, _, err = call(RENDER, ["--dir", str(self.dir), "--task-id", "x"])
        self.assertEqual(code, 0, err)
        html = self.read_html("x")
        self.assertNotIn("<script>alert(1)</script>", html)
        self.assertIn("&lt;script&gt;", html)

    def test_high_contrast_changes_only_the_label_color(self) -> None:
        self.seed()
        self.render()
        default = self.read_html()
        self.render("--high-contrast")
        contrasted = self.read_html()
        self.assertNotEqual(default, contrasted)
        for var, hex_value in EXPECTED_COLORS.items():
            self.assertIn(f"{var}: {hex_value};", contrasted)
        self.assertIn(".task .status { color: var(--ink); }", contrasted)

    def test_renderer_is_idempotent(self) -> None:
        self.seed()
        self.render()
        first = self.read_html()
        self.render()
        self.assertEqual(first, self.read_html())

    def test_phase_header_shows_verified_count(self) -> None:
        self.seed()
        self.render()
        self.assertIn("1/6 verified", self.read_html())

    # -- progress bar ---------------------------------------------------

    def test_progress_bar_reports_verified_fraction(self) -> None:
        self.seed()  # one verified of six
        self.render()
        html = self.read_html()
        self.assertIn('class="progress"', html)
        self.assertIn("1 / 6 tasks verified", html)
        self.assertIn("width: 16.7%", html)

    def test_progress_bar_is_accessible(self) -> None:
        self.seed()
        self.render()
        html = self.read_html()
        self.assertIn('role="progressbar"', html)
        self.assertIn('aria-valuenow="1"', html)
        self.assertIn('aria-valuemax="6"', html)

    def test_progress_bar_counts_only_verified(self) -> None:
        # Five more tasks exist but none are verified: the bar must stay where it was.
        self.seed()
        self.render()
        html = self.read_html()
        self.assertIn("1 / 6 tasks verified", html)
        self.assertNotIn("width: 100.0%", html)

    def test_progress_bar_handles_zero_tasks(self) -> None:
        self.state("init", "--task-id", "empty", "--title", "Empty")
        code, _, err = call(
            RENDER, ["--dir", str(self.dir), "--task-id", "empty"]
        )
        self.assertEqual(code, 0, err)
        html = self.read_html("empty")
        self.assertIn("0 / 0 tasks verified", html)
        self.assertIn("width: 0.0%", html)

    def test_progress_bar_reaches_full_when_all_verified(self) -> None:
        self.state("init", "--task-id", "one", "--title", "One")
        self.state(
            "add", "--task-id", "one", "--phase", "P", "--item", "only",
            "--accepts", "it works",
        )
        self.state(
            "set", "--task-id", "one", "--item", "P1.1",
            "--status", "completed-verified", "--evidence", "ran it",
        )
        call(RENDER, ["--dir", str(self.dir), "--task-id", "one"])
        html = self.read_html("one")
        self.assertIn("1 / 1 tasks verified", html)
        self.assertIn("width: 100.0%", html)

    # -- validation ----------------------------------------------------

    def test_validate_passes_on_seeded_state(self) -> None:
        self.seed()
        code, out, err = self.state("validate", "--task-id", "t1")
        self.assertEqual(code, 0, out + err)

    def test_validate_flags_missing_acceptance_criterion(self) -> None:
        self.seed()
        path = self.dir / "t1.json"
        data = json.loads(path.read_text(encoding="utf-8"))
        data["phases"][0]["tasks"][0]["accepts"] = ""
        path.write_text(json.dumps(data), encoding="utf-8")
        code, out, _ = self.state("validate", "--task-id", "t1")
        self.assertEqual(code, 2)
        self.assertIn("no acceptance criterion", out)

    def test_validate_flags_verified_without_evidence(self) -> None:
        self.seed()
        path = self.dir / "t1.json"
        data = json.loads(path.read_text(encoding="utf-8"))
        data["phases"][0]["tasks"][0]["evidence"] = ""
        path.write_text(json.dumps(data), encoding="utf-8")
        code, out, _ = self.state("validate", "--task-id", "t1")
        self.assertEqual(code, 2)
        self.assertIn("without evidence", out)


if __name__ == "__main__":
    unittest.main(verbosity=2)
