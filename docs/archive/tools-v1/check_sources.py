#!/usr/bin/env python3
"""Audit the freshness of skill sources against the 90-day staleness rule.

Section 5 of the build specification: a skill more than 90 days past `last_verified` must be
re-verified online before it is used. This script does the *detection* half — it reports which
skills are due and exits non-zero so CI notices — and deliberately does not fetch or edit anything.

Usage:
    python scripts/check_sources.py
    python scripts/check_sources.py --max-age 30
    python scripts/check_sources.py --json

Exit codes: 0 nothing stale, 1 at least one skill is stale, 2 unreadable repository.
"""

from __future__ import annotations

import argparse
import json
import sys
from datetime import date, datetime
from pathlib import Path

try:
    import yaml
except ImportError:  # pragma: no cover
    print("error: PyYAML is required", file=sys.stderr)
    raise SystemExit(2)

ROOT = Path(__file__).resolve().parent.parent
SKILLS = ROOT / "skills"

DEFAULT_MAX_AGE = 90
WARN_AGE = 60


def parse_date(value: object) -> date | None:
    if isinstance(value, date):
        return value
    if isinstance(value, datetime):
        return value.date()
    if isinstance(value, str):
        try:
            return datetime.strptime(value.strip(), "%Y-%m-%d").date()
        except ValueError:
            return None
    return None


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Report stale skill verification dates.")
    parser.add_argument(
        "--max-age",
        type=int,
        default=DEFAULT_MAX_AGE,
        help=f"days before a skill counts as stale (default {DEFAULT_MAX_AGE})",
    )
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args(argv)

    if not SKILLS.is_dir():
        print(f"error: no skills directory at {SKILLS}", file=sys.stderr)
        return 2

    today = date.today()
    rows: list[dict] = []
    unreadable: list[str] = []

    for skill_dir in sorted(p for p in SKILLS.iterdir() if p.is_dir()):
        path = skill_dir / "metadata.yaml"
        if not path.is_file():
            unreadable.append(f"{skill_dir.name}: no metadata.yaml")
            continue
        try:
            data = yaml.safe_load(path.read_text(encoding="utf-8")) or {}
        except yaml.YAMLError as exc:
            unreadable.append(f"{skill_dir.name}: bad YAML: {exc}")
            continue

        verified = parse_date(data.get("last_verified"))
        if verified is None:
            unreadable.append(f"{skill_dir.name}: no parseable last_verified")
            continue

        age = (today - verified).days
        if age > args.max_age:
            status = "stale"
        elif age > WARN_AGE:
            status = "due"
        else:
            status = "current"

        oldest_source = None
        for source in data.get("sources") or []:
            if not isinstance(source, dict):
                continue
            checked = parse_date(source.get("last_checked"))
            if checked and (oldest_source is None or checked < oldest_source):
                oldest_source = checked

        rows.append(
            {
                "skill": skill_dir.name,
                "last_verified": verified.isoformat(),
                "age_days": age,
                "status": status,
                "oldest_source": oldest_source.isoformat() if oldest_source else None,
            }
        )

    stale = [row for row in rows if row["status"] == "stale"]

    if args.json:
        print(json.dumps({"rows": rows, "unreadable": unreadable, "max_age": args.max_age}, indent=2))
    else:
        header = f"{'skill':<26} {'verified':<12} {'age':>5}  status"
        print(header)
        print("-" * len(header))
        for row in sorted(rows, key=lambda r: -r["age_days"]):
            print(
                f"{row['skill']:<26} {row['last_verified']:<12} "
                f"{row['age_days']:>4}d  {row['status']}"
            )
        for problem in unreadable:
            print(f"error: {problem}", file=sys.stderr)
        print(
            f"\n{len(rows)} skill(s) checked; {len(stale)} stale beyond {args.max_age} days"
        )

    if unreadable:
        return 2
    return 1 if stale else 0


if __name__ == "__main__":
    raise SystemExit(main())
