#!/usr/bin/env python3
"""Render a persisted execution checklist as color-coded HTML.

Structure and palette follow templates/CHECKLIST.template.html. Status is encoded by CSS class,
never by emoji.

Usage:
    python render_checklist.py --task-id my-task
    python render_checklist.py --task-id my-task --fragment   # inline widget body
    python render_checklist.py --task-id my-task --high-contrast
    python render_checklist.py --task-id my-task --open

Exit codes: 0 ok, 2 bad state file or unknown status, 1 I/O failure.
"""

from __future__ import annotations

import argparse
import html
import json
import os
import sys
import webbrowser
from pathlib import Path

# The six fixed statuses. Order matters for the legend.
STATUSES = {
    "completed-verified": "Completed · Verified",
    "completed-pending": "Completed · Pending",
    "blocked": "Blocked",
    "in-progress": "In Progress",
    "needs-input": "Needs Input",
    "not-started": "Not Started",
}

STATUS_VAR = {
    "completed-verified": "--green",
    "completed-pending": "--blue",
    "blocked": "--red",
    "in-progress": "--yellow",
    "needs-input": "--purple",
    "not-started": "--gray",
}

BASE_CSS = """
  :root {
    --green: #22c55e;
    --blue: #3b82f6;
    --red: #ef4444;
    --yellow: #eab308;
    --purple: #a855f7;
    --gray: #6b7280;
    --ink: #111827;
    --muted: #4b5563;
    --rule: #e5e7eb;
  }
  * { box-sizing: border-box; }
  body { font-family: system-ui, -apple-system, "Segoe UI", sans-serif; max-width: 800px;
         margin: 2rem auto; padding: 0 1rem; color: var(--ink); line-height: 1.5; }
  h1 { font-size: 1.5rem; margin: 0 0 .25rem; }
  .meta { color: var(--muted); font-size: .85rem; margin: 0 0 1.5rem; }
  .meta code { background: #f3f4f6; padding: .1rem .3rem; border-radius: 3px; }
  .phase-block { margin: 0 0 1.75rem; }
  .progress-block { margin: 0 0 1.5rem; }
  .progress-head { display: flex; justify-content: space-between; gap: 1rem;
                   font-size: .8rem; color: var(--muted); margin-bottom: .4rem; }
  .progress { height: 6px; background: #e5e7eb; border-radius: 999px; overflow: hidden; }
  .progress-fill { height: 100%; background: var(--green); border-radius: 999px;
                   transition: width 200ms ease; }
  .phase-block h2 { font-size: .95rem; text-transform: uppercase; letter-spacing: .06em;
                    color: var(--muted); border-bottom: 1px solid var(--rule);
                    padding-bottom: .35rem; margin: 0 0 .75rem; display: flex;
                    justify-content: space-between; gap: 1rem; }
  .phase-count { font-weight: 400; letter-spacing: 0; text-transform: none; }
  .task { padding: 12px; margin: 8px 0; border-left: 4px solid var(--gray); background: #f9fafb; }
  .completed-verified { border-color: var(--green); background: #f0fdf4; }
  .completed-pending { border-color: var(--blue); background: #eff6ff; }
  .blocked { border-color: var(--red); background: #fef2f2; }
  .in-progress { border-color: var(--yellow); background: #fefce8; }
  .needs-input { border-color: var(--purple); background: #faf5ff; }
  .not-started { border-color: var(--gray); background: #f9fafb; }
  .status { font-weight: bold; text-transform: uppercase; font-size: 0.75em; letter-spacing: 0.05em; }
  .completed-verified .status { color: var(--green); }
  .completed-pending .status { color: var(--blue); }
  .blocked .status { color: var(--red); }
  .in-progress .status { color: var(--yellow); }
  .needs-input .status { color: var(--purple); }
  .not-started .status { color: var(--gray); }
  .task p { margin: .3rem 0 0; }
  .task .accepts, .task .evidence { font-size: .82rem; color: var(--muted); }
  .task .evidence { font-family: ui-monospace, "Cascadia Code", Consolas, monospace; }
  .empty { color: var(--muted); font-style: italic; }
"""

# The template's status label color (--yellow on #fefce8, etc.) is decorative, not readable text:
# #eab308 on #fefce8 is ~1.8:1. This mode keeps the border and tint (so the color coding survives)
# and sets the label to body ink, which is 16.9:1 on the tint.
HIGH_CONTRAST_CSS = """
  .task .status { color: var(--ink); }
"""


def fail(msg: str, code: int = 2) -> "NoReturn":  # type: ignore[name-defined]
    print(f"error: {msg}", file=sys.stderr)
    raise SystemExit(code)


def load_state(path: Path) -> dict:
    if not path.is_file():
        fail(f"state file not found: {path}")
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        fail(f"state file is not valid JSON ({path}): {exc}")
    if not isinstance(data, dict):
        fail("state file root must be an object")
    return data


def normalise(state: dict, path: Path) -> tuple[list[dict], list[str]]:
    """Return (phases, warnings). Reject unknown statuses."""
    phases = state.get("phases") or []
    if not isinstance(phases, list):
        fail("'phases' must be a list")
    warnings: list[str] = []
    for pi, phase in enumerate(phases, start=1):
        if not isinstance(phase, dict):
            fail(f"phase {pi} must be an object")
        phase.setdefault("id", f"P{pi}")
        phase.setdefault("name", f"Phase {pi}")
        tasks = phase.get("tasks") or []
        if not isinstance(tasks, list):
            fail(f"phase {phase['id']} 'tasks' must be a list")
        for ti, task in enumerate(tasks, start=1):
            if not isinstance(task, dict):
                fail(f"task {ti} in phase {phase['id']} must be an object")
            task.setdefault("id", f"{phase['id']}.{ti}")
            task.setdefault("title", "(untitled)")
            status = task.get("status", "not-started")
            if status not in STATUSES:
                fail(
                    f"unknown status {status!r} on {task['id']}; "
                    f"expected one of {', '.join(STATUSES)}"
                )
            task["status"] = status
            if status == "completed-verified" and not task.get("evidence"):
                warnings.append(f"{task['id']} is completed-verified with no evidence")
    return phases, warnings


def count(tasks: list[dict], status: str) -> int:
    return sum(1 for t in tasks if t.get("status") == status)


def render_phase(phase: dict) -> str:
    tasks = phase.get("tasks") or []
    verified = count(tasks, "completed-verified")
    total = len(tasks)
    out = ['  <section class="phase-block">']
    out.append(
        f'    <h2>{html.escape(str(phase.get("name")))}'
        f'<span class="phase-count">{verified}/{total} verified</span></h2>'
    )
    if not tasks:
        out.append('    <p class="empty">No tasks recorded for this phase.</p>')
    for task in tasks:
        status = task["status"]
        out.append(f'    <div class="task {status}">')
        out.append(f'      <span class="status">{STATUSES[status]}</span>')
        out.append(f'      <p>{html.escape(str(task.get("title")))}</p>')
        if task.get("accepts"):
            out.append(
                f'      <p class="accepts">Acceptance: {html.escape(str(task["accepts"]))}</p>'
            )
        if task.get("evidence"):
            out.append(
                f'      <p class="evidence">Evidence: {html.escape(str(task["evidence"]))}</p>'
            )
        out.append("    </div>")
    out.append("  </section>")
    return "\n".join(out)


def render_body(state: dict, phases: list[dict]) -> str:
    title = str(state.get("title") or state.get("task_id") or "Untitled task")
    objective = state.get("objective")
    all_tasks = [t for p in phases for t in (p.get("tasks") or [])]
    done = count(all_tasks, "completed-verified")
    pending = count(all_tasks, "completed-pending")
    blocked = count(all_tasks, "blocked")
    parts = ["<h1>Execution Checklist</h1>"]
    meta = [f"<strong>{html.escape(title)}</strong>"]
    if state.get("task_id"):
        meta.append(f"task <code>{html.escape(str(state['task_id']))}</code>")
    meta.append(f"{done}/{len(all_tasks)} verified")
    if pending:
        meta.append(f"{pending} pending verification")
    if blocked:
        meta.append(f"{blocked} blocked")
    if state.get("updated"):
        meta.append(f"updated {html.escape(str(state['updated']))}")
    parts.append(f'<p class="meta">{" · ".join(meta)}</p>')
    if objective:
        parts.append(f'<p class="meta">Objective: {html.escape(str(objective))}</p>')

    # Progress bar. It fills on verified only: a blue "pending" must never read as done.
    total = len(all_tasks)
    percent = (done / total * 100) if total else 0.0
    parts.append('  <div class="progress-block">')
    parts.append(
        f'    <div class="progress-head"><span>Overall progress</span>'
        f'<span>{done} / {total} tasks verified</span></div>'
    )
    parts.append(
        f'    <div class="progress" role="progressbar" aria-valuemin="0" aria-valuemax="{total}"'
        f' aria-valuenow="{done}" aria-label="{done} of {total} tasks verified">'
        f'<div class="progress-fill" style="width: {percent:.1f}%"></div></div>'
    )
    parts.append("  </div>")

    parts.append('<div id="checklist">')
    if not phases:
        parts.append('  <p class="empty">No phases recorded yet.</p>')
    for phase in phases:
        parts.append(render_phase(phase))
    parts.append("</div>")
    return "\n".join(parts)


def build_css(high_contrast: bool) -> str:
    return BASE_CSS + (HIGH_CONTRAST_CSS if high_contrast else "")


def build_document(state: dict, phases: list[dict], high_contrast: bool) -> str:
    title = str(state.get("title") or "Execution Checklist")
    return (
        "<!DOCTYPE html>\n"
        '<html lang="en">\n<head>\n<meta charset="utf-8">\n'
        '<meta name="viewport" content="width=device-width, initial-scale=1">\n'
        f"<title>Execution Checklist — {html.escape(title)}</title>\n"
        f"<style>{build_css(high_contrast)}</style>\n</head>\n<body>\n"
        f"{render_body(state, phases)}\n</body>\n</html>\n"
    )


def build_fragment(state: dict, phases: list[dict], high_contrast: bool) -> str:
    return f"<style>{build_css(high_contrast)}</style>\n{render_body(state, phases)}\n"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Render an execution checklist to HTML.")
    parser.add_argument("--task-id", required=True, help="task id; resolves to <dir>/<id>.json")
    parser.add_argument(
        "--dir",
        default=os.environ.get("EXECUTION_DIR", "docs/execution"),
        help="state directory (default: docs/execution, or $EXECUTION_DIR)",
    )
    parser.add_argument("--out", help="output path (default: <dir>/<task-id>.html)")
    parser.add_argument("--fragment", action="store_true", help="emit a body-only fragment")
    parser.add_argument("--high-contrast", action="store_true", help="readable status labels")
    parser.add_argument("--open", action="store_true", help="open the result in a browser")
    args = parser.parse_args(argv)

    state_dir = Path(args.dir)
    state_path = state_dir / f"{args.task_id}.json"
    state = load_state(state_path)
    phases, warnings = normalise(state, state_path)

    if args.fragment:
        sys.stdout.write(build_fragment(state, phases, args.high_contrast))
        for warning in warnings:
            print(f"warning: {warning}", file=sys.stderr)
        return 0

    out_path = Path(args.out) if args.out else state_dir / f"{args.task_id}.html"
    out_path.parent.mkdir(parents=True, exist_ok=True)
    try:
        out_path.write_text(
            build_document(state, phases, args.high_contrast), encoding="utf-8"
        )
    except OSError as exc:
        fail(f"cannot write {out_path}: {exc}", code=1)

    print(f"rendered {out_path}")
    for warning in warnings:
        print(f"warning: {warning}", file=sys.stderr)
    if args.open:
        webbrowser.open(out_path.resolve().as_uri())
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
