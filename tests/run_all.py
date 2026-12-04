#!/usr/bin/env python3
"""Run the full verification suite.

1. Structural validation (`tests/validate_system.py`)
2. Every skill's functional tests (`skills/*/tests/test_*.py`)
3. Repository tooling smoke tests (`scripts/*.py --help`)

Each stage runs as a subprocess so one crash cannot mask the others, and so the
output of a failing test is visible in full.

Usage:
    python tests/run_all.py
    python tests/run_all.py --skip-system
    python tests/run_all.py --quiet

Exit codes: 0 everything passed, 1 at least one stage failed, 2 nothing to run.
"""

from __future__ import annotations

import argparse
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PY = sys.executable


def run(label: str, argv: list[str], quiet: bool) -> tuple[bool, float, str]:
    started = time.monotonic()
    result = subprocess.run(argv, capture_output=True, text=True, cwd=str(ROOT))
    elapsed = time.monotonic() - started
    ok = result.returncode == 0
    output = (result.stdout + result.stderr).strip()
    if not quiet or not ok:
        print(f"[{'PASS' if ok else 'FAIL'}] {label}  ({elapsed:.1f}s)")
        if not ok or not quiet:
            for line in output.splitlines()[-25:]:
                print(f"       {line}")
    return ok, elapsed, output


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Run the full verification suite.")
    parser.add_argument("--skip-system", action="store_true", help="skip structural validation")
    parser.add_argument("--quiet", action="store_true", help="print only failures and the summary")
    args = parser.parse_args(argv)

    stages: list[tuple[str, list[str]]] = []

    if not args.skip_system:
        stages.append(("structural validation", [PY, "tests/validate_system.py"]))

    for test in sorted((ROOT / "tests").glob("test_*.py")):
        stages.append((f"{test.stem}", [PY, str(test.relative_to(ROOT))]))

    for test in sorted((ROOT / "skills").glob("*/tests/test_*.py")):
        stages.append((f"{test.parts[-3]} tests", [PY, str(test.relative_to(ROOT))]))

    for script in sorted((ROOT / "scripts").glob("*.py")):
        stages.append((f"{script.name} --help", [PY, str(script.relative_to(ROOT)), "--help"]))

    if not stages:
        print("error: nothing to run", file=sys.stderr)
        return 2

    print(f"running {len(stages)} stage(s)\n")
    failures: list[str] = []
    total = 0.0
    for label, command in stages:
        ok, elapsed, _ = run(label, command, args.quiet)
        total += elapsed
        if not ok:
            failures.append(label)

    print()
    if failures:
        print(f"{len(stages) - len(failures)}/{len(stages)} passed in {total:.1f}s")
        print("failed:")
        for name in failures:
            print(f"  - {name}")
        return 1
    print(f"all {len(stages)} stage(s) passed in {total:.1f}s")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
