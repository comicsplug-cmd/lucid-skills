#!/usr/bin/env python3
"""Pick the Lucid domain to research next: lowest principle coverage first.

  next.py --root ~/lucid-skills/skills [--skip a,b] [--json]

Coverage = components with at least one principle / components. Ties break on the domain with
more empty components, then on the alphabetically first name, so a run is reproducible.
"""
import argparse
import json
import sys
from pathlib import Path

TIERS = ("must-follow", "consult", "inspiration")


def tier_of(d):
    f = d / "Default.md"
    if not f.is_file():
        return None
    import re
    t = f.read_text(encoding="utf-8", errors="replace")
    m = re.search(r"^priority:\s*(\S+)\s*$", t[:400], re.M)
    return m.group(1) if m and m.group(1) in TIERS else None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--skip", default="", help="comma-separated domains already done")
    ap.add_argument("--json", action="store_true")
    a = ap.parse_args()

    root = Path(a.root).expanduser().resolve()
    if not root.is_dir():
        sys.exit(f"next: no skills tree at {root}")
    skip = {s.strip() for s in a.skip.split(",") if s.strip()}

    rows = []
    for d in sorted(p for p in root.iterdir() if p.is_dir()):
        # Only a directory with a Default.md is a domain; the router and the updater are not.
        if not (d / "Default.md").is_file():
            continue
        comps = [c for c in d.iterdir() if c.is_dir()]
        if not comps:
            continue
        empty = [c.name for c in comps if not list(c.glob("Principles/*.md"))]
        princ = len(list(d.glob("*/Principles/*.md")))
        rows.append({
            "domain": d.name,
            "components": len(comps),
            "with_principles": len(comps) - len(empty),
            "coverage": round((len(comps) - len(empty)) / len(comps), 3),
            "empty": empty,
            "principles": princ,
            "tier": tier_of(d),
            "skip": d.name in skip,
        })

    live = [r for r in rows if not r["skip"]] or rows
    live.sort(key=lambda r: (r["coverage"], -len(r["empty"]), r["domain"]))
    pick = live[0]

    if a.json:
        print(json.dumps({"pick": pick, "queue": live}, indent=2))
        return

    print(f"next domain   {pick['domain']}  (tier: {pick['tier']})")
    print(f"coverage      {pick['coverage']:.0%}  "
          f"{pick['with_principles']}/{pick['components']} components, {pick['principles']} principles")
    print(f"empty         {', '.join(pick['empty']) if pick['empty'] else 'none'}")
    print()
    print("queue (coverage, domain):")
    for r in live[:6]:
        print(f"  {r['coverage']:5.0%}  {r['domain']:24} {len(r['empty'])} empty")


if __name__ == "__main__":
    main()
