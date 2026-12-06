#!/usr/bin/env python3
"""Run every check the repository enforces.

    python3 tests/run_all.py

Exit code 0 only if every stage passes. Stages that are skipped say so — a silent
skip is indistinguishable from a pass, which is the failure mode this file exists
to prevent.
"""
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CLI = os.path.join(ROOT, "tools", "aiskill", "aiskill.py")

STAGES = [
    ("structure, budget, depth, registry", [sys.executable, CLI, "validate"]),
    ("boundary map (self-loops)", [sys.executable, CLI, "deps"]),
    ("registry is current", [sys.executable, CLI, "registry"]),
]


def run(name, cmd):
    print(f"\n── {name} " + "─" * max(0, 56 - len(name)), flush=True)
    r = subprocess.run(cmd, cwd=ROOT)
    print(f"   exit {r.returncode}", flush=True)
    return r.returncode == 0


def smoke():
    """Render the example COS.md. Proves the renderer parses a real file."""
    print("\n── render smoke test " + "─" * 39)
    example = os.path.join(ROOT, "docs", "examples", "COS.example.md")
    out = "/tmp/aiskill-smoke.html"
    r = subprocess.run([sys.executable, CLI, "render", "--cos", example, "--out", out],
                       cwd=ROOT, capture_output=True, text=True)
    if r.returncode != 0:
        print("   FAIL:", r.stderr.strip() or r.stdout.strip())
        return False
    if not os.path.exists(out):
        print("   FAIL: no output file")
        return False
    html = open(out, encoding="utf-8").read()
    missing = [s for s in ("Completed · Verified", "Blocked", "In Progress")
               if s not in html]
    if missing:
        print(f"   FAIL: statuses missing from render: {missing}")
        return False
    print(f"   ok — {len(html)} bytes, statuses present")
    return True


def main():
    ok = True
    for name, cmd in STAGES:
        ok = run(name, cmd) and ok
    ok = smoke() and ok

    print("\n" + "=" * 62)
    print("ALL STAGES PASSED" if ok else "FAILURES PRESENT")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
