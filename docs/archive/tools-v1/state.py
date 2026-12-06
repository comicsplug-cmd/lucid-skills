#!/usr/bin/env python3
"""Manage the persisted execution-checklist state file.

The state file is the single source of truth for task status. It lives at
docs/execution/<task-id>.json and is written atomically.

Commands:
    init      create a state file
    add       append a task to a phase (creating the phase if needed)
    set       change a task's status and/or evidence
    show      print the current state as a table
    list      list all state files in the directory
    validate  check statuses and evidence discipline

Exit codes: 0 ok, 2 invalid input or state, 1 I/O failure.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys
import tempfile
from datetime import datetime, timezone
from pathlib import Path

STATUSES = (
    "completed-verified",
    "completed-pending",
    "blocked",
    "in-progress",
    "needs-input",
    "not-started",
)

TASK_ID_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._-]{0,79}$")


def now() -> str:
    return datetime.now(timezone.utc).replace(microsecond=0).isoformat()


def fail(msg: str, code: int = 2) -> "NoReturn":  # type: ignore[name-defined]
    print(f"error: {msg}", file=sys.stderr)
    raise SystemExit(code)


def state_path(directory: Path, task_id: str) -> Path:
    if not TASK_ID_RE.match(task_id):
        fail(f"invalid task id {task_id!r}: use letters, digits, dot, dash, underscore")
    return directory / f"{task_id}.json"


def load(path: Path) -> dict:
    if not path.is_file():
        fail(f"no such task: {path}")
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        fail(f"{path} is not valid JSON: {exc}")
    if not isinstance(data, dict):
        fail(f"{path}: root must be an object")
    return data


def save(path: Path, data: dict) -> None:
    data["updated"] = now()
    path.parent.mkdir(parents=True, exist_ok=True)
    fd, tmp = tempfile.mkstemp(dir=str(path.parent), suffix=".tmp")
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as handle:
            json.dump(data, handle, indent=2, ensure_ascii=False)
            handle.write("\n")
        os.replace(tmp, path)
    except OSError as exc:
        try:
            os.unlink(tmp)
        except OSError:
            pass
        fail(f"cannot write {path}: {exc}", code=1)


def find_phase(data: dict, name: str, create: bool = True) -> dict | None:
    phases = data.setdefault("phases", [])
    for phase in phases:
        if phase.get("name", "").casefold() == name.casefold():
            return phase
    if not create:
        return None
    phase = {"id": f"P{len(phases) + 1}", "name": name, "tasks": []}
    phases.append(phase)
    return phase


def find_task(data: dict, item_id: str) -> tuple[dict, dict] | tuple[None, None]:
    for phase in data.get("phases", []):
        for task in phase.get("tasks", []):
            if task.get("id", "").casefold() == item_id.casefold():
                return phase, task
    return None, None


def cmd_init(args: argparse.Namespace) -> int:
    path = state_path(Path(args.dir), args.task_id)
    if path.exists() and not args.force:
        fail(f"{path} already exists; pass --force to overwrite")
    data = {
        "task_id": args.task_id,
        "title": args.title,
        "objective": args.objective or "",
        "created": now(),
        "updated": now(),
        "approval": args.approval,
        "phases": [],
        "risks": [],
        "rollback": "",
    }
    save(path, data)
    print(f"created {path}")
    return 0


def cmd_add(args: argparse.Namespace) -> int:
    path = state_path(Path(args.dir), args.task_id)
    data = load(path)
    phase = find_phase(data, args.phase)
    assert phase is not None
    tasks = phase.setdefault("tasks", [])
    item_id = args.id or f"{phase['id']}.{len(tasks) + 1}"
    if any(t.get("id") == item_id for p in data["phases"] for t in p.get("tasks", [])):
        fail(f"task id {item_id} already exists")
    tasks.append(
        {
            "id": item_id,
            "title": args.item,
            "status": args.status,
            "accepts": args.accepts or "",
            "evidence": "",
        }
    )
    save(path, data)
    print(f"added {item_id}: {args.item}")
    return 0


def cmd_set(args: argparse.Namespace) -> int:
    path = state_path(Path(args.dir), args.task_id)
    data = load(path)
    _, task = find_task(data, args.item)
    if task is None:
        fail(f"no task {args.item!r} in {path}")
    if args.status:
        task["status"] = args.status
    if args.evidence is not None:
        task["evidence"] = args.evidence
    if task["status"] == "completed-verified" and not task.get("evidence"):
        print(
            f"warning: {task['id']} is completed-verified with no evidence; "
            "use --evidence or set completed-pending",
            file=sys.stderr,
        )
    save(path, data)
    print(f"{task['id']} -> {task['status']}")
    return 0


def cmd_show(args: argparse.Namespace) -> int:
    path = state_path(Path(args.dir), args.task_id)
    data = load(path)
    print(f"{data.get('title', '(untitled)')}  [{data.get('task_id')}]")
    if data.get("objective"):
        print(f"objective: {data['objective']}")
    print(f"approval:  {data.get('approval', 'unrecorded')}")
    total = verified = 0
    for phase in data.get("phases", []):
        print(f"\n{phase.get('id')}  {phase.get('name')}")
        for task in phase.get("tasks", []):
            total += 1
            verified += task.get("status") == "completed-verified"
            print(f"  {task.get('id'):<8} {task.get('status'):<19} {task.get('title')}")
    print(f"\n{verified}/{total} verified")
    return 0


def cmd_list(args: argparse.Namespace) -> int:
    directory = Path(args.dir)
    if not directory.is_dir():
        print(f"no state directory at {directory}")
        return 0
    files = sorted(directory.glob("*.json"))
    if not files:
        print(f"no state files in {directory}")
        return 0
    for path in files:
        try:
            data = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            print(f"{path.stem}  (unreadable)")
            continue
        tasks = [t for p in data.get("phases", []) for t in p.get("tasks", [])]
        done = sum(1 for t in tasks if t.get("status") == "completed-verified")
        print(f"{path.stem:<32} {done}/{len(tasks)} verified  {data.get('title', '')}")
    return 0


def cmd_validate(args: argparse.Namespace) -> int:
    path = state_path(Path(args.dir), args.task_id)
    data = load(path)
    problems: list[str] = []
    if data.get("approval") not in {"trivial", "routine", "gated-approved", "unrecorded"}:
        problems.append(f"unrecognised approval value: {data.get('approval')!r}")
    seen: set[str] = set()
    for phase in data.get("phases", []):
        if not phase.get("name"):
            problems.append(f"phase {phase.get('id')} has no name")
        for task in phase.get("tasks", []):
            tid = task.get("id", "?")
            if tid in seen:
                problems.append(f"duplicate task id {tid}")
            seen.add(tid)
            status = task.get("status")
            if status not in STATUSES:
                problems.append(f"{tid}: unknown status {status!r}")
            if status == "completed-verified" and not task.get("evidence"):
                problems.append(f"{tid}: completed-verified without evidence")
            if not task.get("accepts"):
                problems.append(f"{tid}: no acceptance criterion recorded")
    if problems:
        print(f"{len(problems)} problem(s) in {path}:")
        for problem in problems:
            print(f"  - {problem}")
        return 2
    print(f"{path}: {len(seen)} task(s), all valid")
    return 0


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="Execution checklist state manager.")
    parser.add_argument(
        "--dir",
        default=os.environ.get("EXECUTION_DIR", "docs/execution"),
        help="state directory (default: docs/execution or $EXECUTION_DIR)",
    )
    sub = parser.add_subparsers(dest="command", required=True)

    p_init = sub.add_parser("init", help="create a state file")
    p_init.add_argument("--task-id", required=True)
    p_init.add_argument("--title", required=True)
    p_init.add_argument("--objective", default="")
    p_init.add_argument(
        "--approval",
        default="unrecorded",
        choices=["trivial", "routine", "gated-approved", "unrecorded"],
    )
    p_init.add_argument("--force", action="store_true")
    p_init.set_defaults(func=cmd_init)

    p_add = sub.add_parser("add", help="append a task to a phase")
    p_add.add_argument("--task-id", required=True)
    p_add.add_argument("--phase", required=True)
    p_add.add_argument("--item", required=True, help="task title")
    p_add.add_argument("--accepts", default="", help="falsifiable acceptance criterion")
    p_add.add_argument("--id", help="explicit task id (default: P<phase>.<n>)")
    p_add.add_argument("--status", default="not-started", choices=list(STATUSES))
    p_add.set_defaults(func=cmd_add)

    p_set = sub.add_parser("set", help="change a task's status or evidence")
    p_set.add_argument("--task-id", required=True)
    p_set.add_argument("--item", required=True, help="task id, e.g. P1.2")
    p_set.add_argument("--status", choices=list(STATUSES))
    p_set.add_argument("--evidence", help="command output or observation proving it")
    p_set.set_defaults(func=cmd_set)

    p_show = sub.add_parser("show", help="print the current state")
    p_show.add_argument("--task-id", required=True)
    p_show.set_defaults(func=cmd_show)

    p_list = sub.add_parser("list", help="list state files")
    p_list.set_defaults(func=cmd_list)

    p_val = sub.add_parser("validate", help="check statuses and evidence discipline")
    p_val.add_argument("--task-id", required=True)
    p_val.set_defaults(func=cmd_validate)

    return parser


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    if not hasattr(args, "func"):
        parser.print_help()
        return 2
    return int(args.func(args))


if __name__ == "__main__":
    raise SystemExit(main())
