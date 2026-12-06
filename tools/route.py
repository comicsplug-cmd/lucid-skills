#!/usr/bin/env python3
"""Keep the classifier's table honest.

The classifier routes to skills by name, so a name that no longer exists sends
work nowhere and a skill that exists but is missing from the table is invisible.
Neither shows up as an error — the request just goes to the wrong place. This
compares the table against what is actually installed.

  python3 tools/route.py            # check, exit 1 on drift
  python3 tools/route.py --table    # draft table rows from the live install
"""

from __future__ import annotations

import os
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
CLASSIFIER = ROOT / "skills" / "classifier" / "SKILL.md"
SKILLS_DIR = pathlib.Path(os.environ.get("LUCID_SKILLS_DIR",
                                         pathlib.Path.home() / ".workbuddy" / "skills"))

# Skills that ship in this repo, so they are not "missing" before installation.
LOCAL = {p.name for p in (ROOT / "skills").iterdir() if (p / "SKILL.md").is_file()}

# The router does not route to itself, so it is never a table row.
SELF = "classifier"


def table_names() -> set[str]:
    text = CLASSIFIER.read_text(encoding="utf-8")
    # The skill is named in the first cell of a table row, as **name** or `name`.
    names = set()
    for row in re.findall(r"^\|([^|]+)\|", text, re.M):
        for m in re.finditer(r"\*\*([a-z0-9-]+)\*\*|`([a-z0-9-]+)`", row):
            names.add(m.group(1) or m.group(2))
    return names


def installed() -> set[str]:
    """Skills that can receive work. The classifier never routes to itself."""
    if not SKILLS_DIR.is_dir():
        return set()
    return {p.name for p in SKILLS_DIR.iterdir()
            if p.is_dir() and p.name != "classifier"
            and ((p / "SKILL.md").is_file() or p.is_symlink())}


def description_of(name: str) -> str:
    for base in (SKILLS_DIR / name, ROOT / "skills" / name):
        p = base / "SKILL.md"
        if p.is_file():
            text = p.read_text(encoding="utf-8", errors="replace")[:2000]
            m = re.search(r"^description:\s*(.+?)(?=\n[a-z_]+:|\n---)", text, re.S | re.M)
            return " ".join((m.group(1) if m else "").strip().strip('"|').split())
    return ""


def main() -> int:
    named, have = table_names(), (installed() | LOCAL) - {SELF}

    if "--table" in sys.argv:
        for n in sorted(have):
            print(f"| ? | **{n}** | {description_of(n)[:90]} |")
        return 0

    missing = sorted(named - have)      # in the table, not installed
    unlisted = sorted(have - named)     # installed, not in the table

    if not missing and not unlisted:
        print(f"ok — {len(named)} skills in the table, all installed, none unlisted")
        return 0
    for n in missing:
        print(f"stale   {n}: in the table, not installed")
    for n in unlisted:
        print(f"unrouted {n}: installed, missing from the table")
    return 1


if __name__ == "__main__":
    sys.exit(main())
