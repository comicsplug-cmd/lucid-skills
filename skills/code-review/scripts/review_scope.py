#!/usr/bin/env python3
"""Classify the files in a change and recommend a review depth.

Advisory only: it tells a reviewer where to spend attention. It never approves anything.

Usage:
    python review_scope.py --files src/auth/login.rs src/ui/Button.tsx
    git diff --stat | python review_scope.py --diffstat -
    python review_scope.py --files src/api/user.ts --json

Exit codes: 0 always (advisory), 2 on bad input.
"""

from __future__ import annotations

import argparse
import json
import re
import sys

# Checked first: tests, docs, and styles are cheap to review even when they touch risky code.
LOW_FIRST = [
    r"\.md$",
    r"\.mdx$",
    r"(^|/)docs?/",
    r"(^|/)tests?/",
    r"(^|/)spec/",
    r"(^|/)__tests__/",
    r"\.(test|spec)\.[a-z]+$",
    r"\.css$",
    r"\.scss$",
    r"\.svg$",
]

# Correctness failures here are expensive, silent, or irreversible.
HIGH = [
    r"auth",
    r"login",
    r"session",
    r"token",
    r"password",
    r"secret",
    r"crypt",
    r"payment",
    r"billing",
    r"invoice",
    r"permission",
    r"acl",
    r"migrat",
    r"\.sql$",
    r"\.tf$",
    r"terraform",
    r"dockerfile",
    r"k8s",
    r"kube",
    r"deploy",
    r"\.github/",
    r"\.gitlab-ci",
]

MEDIUM = [
    r"(^|/)(api|handler|handlers|route|routes|controller|service|services)/",
    r"(^|/)(repo|repository|store|dao)/",
    r"(^|/)(model|models|schema)/",
    r"(^|/)(config|settings)/",
    r"\.env",
]

LOW = [r"\.txt$", r"\.json$", r"\.ya?ml$", r"\.lock$"]

DIFFSTAT_RE = re.compile(r"^\s*(\S.*?)\s*\|\s*(\d+)\s*([+-]*)\s*$")

RISK_ORDER = {"high": 0, "medium": 1, "low": 2}


def classify(path: str) -> tuple[str, str]:
    """Return (risk, reason)."""
    lowered = path.lower()
    for pattern in LOW_FIRST:
        if re.search(pattern, lowered):
            return "low", "test, docs, or style"
    for pattern in HIGH:
        if re.search(pattern, lowered):
            return "high", f"matches high-risk area /{pattern}/"
    for pattern in MEDIUM:
        if re.search(pattern, lowered):
            return "medium", f"application layer /{pattern}/"
    for pattern in LOW:
        if re.search(pattern, lowered):
            return "low", "data or config file"
    return "medium", "unclassified source file"


def parse_diffstat(lines: list[str]) -> list[tuple[str, int]]:
    """Parse `git diff --stat` output into (path, changed_lines)."""
    out: list[tuple[str, int]] = []
    for line in lines:
        match = DIFFSTAT_RE.match(line.rstrip("\n"))
        if not match:
            continue
        path = match.group(1).strip()
        if path in {"files changed", "file changed"} or "changed," in path:
            continue
        out.append((path, int(match.group(2))))
    return out


def summarise(entries: list[tuple[str, int, str, str]], total_lines: int) -> dict:
    counts = {"high": 0, "medium": 0, "low": 0}
    for _, _, risk, _ in entries:
        counts[risk] += 1

    reasons: list[str] = []
    if total_lines > 400:
        reasons.append(
            f"{total_lines} changed lines exceeds the ~400-line threshold; "
            "split the change or review it in named chunks"
        )
    if len(entries) > 20:
        reasons.append(f"{len(entries)} files is a wide change; check for unrelated edits")
    if counts["high"]:
        reasons.append(
            f"{counts['high']} high-risk file(s): read those first, and escalate to the "
            "cybersecurity checklist if the change touches authentication, payments, or crypto"
        )

    if total_lines > 400 or len(entries) > 20:
        depth = "split"
    elif counts["high"]:
        depth = "deep"
    elif counts["medium"]:
        depth = "standard"
    else:
        depth = "light"

    return {"depth": depth, "counts": counts, "reasons": reasons, "total_lines": total_lines}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Classify a change and suggest review depth.")
    parser.add_argument("--files", nargs="*", default=[], help="changed file paths")
    parser.add_argument(
        "--diffstat",
        help="path to `git diff --stat` output, or - for stdin",
    )
    parser.add_argument("--json", action="store_true", help="machine-readable output")
    args = parser.parse_args(argv)

    paths: list[tuple[str, int]] = [(path, 0) for path in args.files]
    if args.diffstat:
        if args.diffstat == "-":
            text = sys.stdin.read()
        else:
            try:
                with open(args.diffstat, encoding="utf-8") as handle:
                    text = handle.read()
            except OSError as exc:
                print(f"error: cannot read {args.diffstat}: {exc}", file=sys.stderr)
                return 2
        paths.extend(parse_diffstat(text.splitlines()))

    if not paths:
        print(
            "error: no files given. Pass --files or pipe `git diff --stat` with --diffstat -",
            file=sys.stderr,
        )
        return 2

    entries = []
    for path, lines in paths:
        risk, reason = classify(path)
        entries.append((path, lines, risk, reason))
    entries.sort(key=lambda item: (RISK_ORDER[item[2]], -item[1], item[0]))

    total_lines = sum(lines for _, lines, _, _ in entries)
    summary = summarise(entries, total_lines)

    if args.json:
        print(
            json.dumps(
                {
                    "files": [
                        {"path": p, "lines": n, "risk": r, "reason": why}
                        for p, n, r, why in entries
                    ],
                    "summary": summary,
                },
                indent=2,
            )
        )
        return 0

    width = min(max((len(p) for p, _, _, _ in entries), default=10), 60)
    print(f"{'file':<{width}}  {'risk':<6} {'lines':>5}  reason")
    print("-" * (width + 26))
    for path, lines, risk, reason in entries:
        shown = path if len(path) <= width else "..." + path[-(width - 3):]
        print(f"{shown:<{width}}  {risk:<6} {lines:>5}  {reason}")

    print(
        f"\n{len(entries)} file(s), {total_lines} changed line(s) "
        f"— {summary['counts']['high']} high, {summary['counts']['medium']} medium, "
        f"{summary['counts']['low']} low"
    )
    print(f"recommended depth: {summary['depth']}")
    for reason in summary["reasons"]:
        print(f"  - {reason}")
    if not summary["reasons"]:
        print("  - no size or risk flags; a standard pass is enough")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
