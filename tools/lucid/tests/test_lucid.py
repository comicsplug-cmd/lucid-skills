#!/usr/bin/env python3
"""Tests for lucid. Run: python3 tools/lucid/tests/test_lucid.py

The retrieval assertions are the important ones: a corpus that cannot be
reached is indistinguishable from no corpus.
"""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
LUCID = ROOT / "tools" / "lucid" / "lucid.py"

# (query, guide that must appear in the top 3)
QUERIES = [
    ("idempotent create", "backend/idempotency"),
    ("which status code for a duplicate", "backend/status-codes"),
    ("error body shape problem json", "backend/errors"),
    ("page token cursor", "backend/pagination"),
    ("retry backoff jitter", "backend/resilience"),
    ("trace id propagation", "backend/observability"),
    ("deprecate an endpoint sunset", "backend/versioning"),
    ("resource naming url path", "backend/resources"),
    ("outbox event lost on crash", "backend/async-delivery"),
    ("in flight duplicate 409", "backend/idempotency"),
    ("object level authorization", "security/authorization"),
    ("argon2 password hashing", "security/authentication"),
    ("api key in url leak", "security/secrets"),
    ("sql injection parameterized query", "security/input-validation"),
    ("typosquatting dependency audit", "security/dependency-risk"),
    ("stride trust boundary", "security/threat-modelling"),
    ("hydration mismatch", "web/hydration"),
    ("core web vitals lcp", "web/performance"),
    ("wcag focus visible", "web/accessibility"),
    ("server side rendering versus static", "web/rendering-strategy"),
    ("where should state live", "web/state-and-data"),
]

failures: list[str] = []


def run(*args: str) -> subprocess.CompletedProcess:
    return subprocess.run([sys.executable, str(LUCID), *args],
                          capture_output=True, text=True, cwd=ROOT)


def test_retrieval() -> None:
    for query, expected in QUERIES:
        res = run("search", query, "-n", "3")
        try:
            hits = [h["id"] for h in json.loads(res.stdout or "[]")]
        except json.JSONDecodeError:
            failures.append(f"retrieval: {query!r} returned unparseable output")
            continue
        if not any(h.startswith(expected) for h in hits):
            failures.append(f"retrieval: {query!r} -> top3 {hits}, expected {expected}")


def test_every_guide_is_sourced() -> None:
    sys.path.insert(0, str(ROOT / "tools" / "lucid"))
    from lucid import parse_frontmatter  # noqa: E402

    for path in sorted((ROOT / "domains").glob("*/guides/*.md")):
        meta, _ = parse_frontmatter(path.read_text(encoding="utf-8"))
        if not meta.get("sources"):
            failures.append(f"{path.relative_to(ROOT)}: no sources")


def test_frontmatter_roundtrip() -> None:
    sys.path.insert(0, str(ROOT / "tools" / "lucid"))
    from lucid import parse_frontmatter  # noqa: E402

    text = ("---\nid: x\nsummary: a thing\nsources: [a, b]\nload_when: |\n  multi\n  line\n---\n"
            "## How to\nbody\n")
    meta, body = parse_frontmatter(text)
    if meta.get("id") != "x":
        failures.append("frontmatter: id not parsed")
    if meta.get("sources") != ["a", "b"]:
        failures.append(f"frontmatter: inline list -> {meta.get('sources')!r}")
    if meta.get("load_when") != "multi line":
        failures.append(f"frontmatter: block scalar -> {meta.get('load_when')!r}")
    if "## How to" not in body:
        failures.append("frontmatter: body not separated")


def test_check_passes() -> None:
    res = run("check")
    if res.returncode != 0:
        failures.append(f"check: exit {res.returncode}\n{res.stdout}{res.stderr}")


def test_budget() -> None:
    sys.path.insert(0, str(ROOT / "tools" / "lucid"))
    from lucid import count_tokens, parse_frontmatter  # noqa: E402

    for path in sorted((ROOT / "domains").glob("*/guides/*.md")):
        _, body = parse_frontmatter(path.read_text(encoding="utf-8"))
        t = count_tokens(body)
        if t > 700:
            failures.append(f"{path.name}: {t}t over budget")


def report_tokens() -> None:
    """Compare the old charter-shaped skill with this one."""
    sys.path.insert(0, str(ROOT / "tools" / "lucid"))
    from lucid import count_tokens  # noqa: E402

    old = Path("/home/lucidmind/WorkBuddy AI/2026-12-06-04-48-21/ai-engineering-skills")
    rows = []
    if old.is_dir():
        s = old / "skills" / "backend-engineering" / "SKILL.md"
        if s.is_file():
            rows.append(("v1 backend SKILL.md (charter)", count_tokens(s.read_text(encoding="utf-8"))))
        refs = list((old / "skills" / "backend-engineering" / "references").rglob("*.md"))
        if refs:
            rows.append(("v1 references (2 files)",
                         sum(count_tokens(r.read_text(encoding="utf-8")) for r in refs
                             if r.name != "index.md")))
    s = ROOT / "domains" / "backend" / "SKILL.md"
    if s.is_file():
        rows.append(("v2 backend SKILL.md (protocol)", count_tokens(s.read_text(encoding="utf-8"))))
    guides = sorted((ROOT / "domains" / "backend" / "guides").glob("*.md"))
    if guides:
        sizes = [count_tokens(g.read_text(encoding="utf-8")) for g in guides]
        rows.append(("v2 guides (mean, one is loaded)", round(sum(sizes) / len(sizes))))
        rows.append(("v2 whole domain (all 9, never loaded at once)", sum(sizes)))
    print("\n  token economics")
    for label, n in rows:
        print(f"    {label:48} {n:>5}t")


if __name__ == "__main__":
    test_frontmatter_roundtrip()
    test_every_guide_is_sourced()
    test_budget()
    test_retrieval()
    test_check_passes()

    if failures:
        print(f"FAILED — {len(failures)} problem(s)")
        for f in failures:
            print(f"  ✗ {f}")
        sys.exit(1)
    print(f"ok — {len(QUERIES)} retrieval queries, budget, sources, frontmatter, lint")
    report_tokens()
