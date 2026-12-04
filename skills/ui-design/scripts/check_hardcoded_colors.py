#!/usr/bin/env python3
"""Flag hardcoded color values in source files.

The rule this enforces: components reference tokens, never literal colors. A hex in a
component is a value that will survive a rebrand as a mistake.

Usage:
    python check_hardcoded_colors.py src/**/*.css --tokens brand/tokens.json
    python check_hardcoded_colors.py src --tokens brand/tokens.json --quiet

Suppress a specific line with a trailing comment:  /* token-allow: matches legacy logo */

Exit codes: 0 clean, 1 violations found, 2 bad input.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

HEX_RE = re.compile(r"#(?:[0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{3,4})\b")
FUNC_RE = re.compile(r"\b(?:rgb|rgba|hsl|hsla)\s*\(")
ALLOW_RE = re.compile(r"token-allow\b", re.IGNORECASE)

SCAN_SUFFIXES = {
    ".css", ".scss", ".sass", ".less", ".html", ".htm", ".js", ".jsx", ".ts", ".tsx",
    ".vue", ".svelte", ".kt", ".java", ".swift", ".xml", ".svg", ".astro",
}
SKIP_DIRS = {"node_modules", ".git", "dist", "build", "out", ".next", "target", "vendor"}


def expand_hex(value: str) -> str:
    """Expand shorthand hex so #fff and #ffffff compare equal."""
    text = value.strip().lower()
    if len(text) in (4, 5):  # #rgb or #rgba
        return "#" + "".join(ch * 2 for ch in text[1:])
    return text


def token_colors(tokens_path: Path) -> set[str]:
    """Every color value declared anywhere in the token file, normalized to lowercase hex."""
    data = json.loads(tokens_path.read_text(encoding="utf-8"))
    found: set[str] = set()

    def walk(node: object) -> None:
        if isinstance(node, dict):
            for value in node.values():
                walk(value)
        elif isinstance(node, list):
            for value in node:
                walk(value)
        elif isinstance(node, str) and HEX_RE.fullmatch(node.strip()):
            found.add(expand_hex(node))

    walk(data.get("color", {}))
    return found


def iter_files(targets: list[str]) -> tuple[list[Path], list[str]]:
    """Return (files, missing_paths)."""
    files: list[Path] = []
    missing: list[str] = []
    for target in targets:
        path = Path(target)
        if path.is_file():
            files.append(path)
        elif path.is_dir():
            for candidate in sorted(path.rglob("*")):
                if not candidate.is_file():
                    continue
                if any(part in SKIP_DIRS for part in candidate.parts):
                    continue
                if candidate.suffix.lower() in SCAN_SUFFIXES:
                    files.append(candidate)
        else:
            missing.append(target)
    return files, missing


def scan(path: Path, known: set[str]) -> list[tuple[int, str, str]]:
    """Return (line_number, matched_text, line) for each violation."""
    try:
        text = path.read_text(encoding="utf-8", errors="replace")
    except OSError as exc:
        print(f"warning: cannot read {path}: {exc}", file=sys.stderr)
        return []
    violations: list[tuple[int, str, str]] = []
    for number, line in enumerate(text.splitlines(), start=1):
        if ALLOW_RE.search(line):
            continue
        for match in HEX_RE.finditer(line):
            value = expand_hex(match.group(0))
            if value not in known:
                violations.append((number, match.group(0), line.strip()))
        for match in FUNC_RE.finditer(line):
            # rgb()/hsl() are never token references; flag the call itself.
            violations.append((number, match.group(0).rstrip("( "), line.strip()))
    return violations


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Find hardcoded colors outside the token set.")
    parser.add_argument("paths", nargs="+", help="files or directories to scan")
    parser.add_argument("--tokens", required=True, help="path to brand/tokens.json")
    parser.add_argument("--quiet", action="store_true", help="summary only")
    args = parser.parse_args(argv)

    tokens_path = Path(args.tokens)
    if not tokens_path.is_file():
        print(f"error: no such token file: {tokens_path}", file=sys.stderr)
        return 2
    try:
        known = token_colors(tokens_path)
    except json.JSONDecodeError as exc:
        print(f"error: {tokens_path} is not valid JSON: {exc}", file=sys.stderr)
        return 2
    if not known:
        print(f"error: no color values found in {tokens_path}", file=sys.stderr)
        return 2

    files, missing = iter_files(args.paths)
    for target in missing:
        print(f"warning: no such path: {target}", file=sys.stderr)
    if not files:
        if missing:
            print("error: no scannable files found", file=sys.stderr)
            return 2
        print("clean: no scannable files, nothing to check")
        return 0

    total = 0
    for path in files:
        violations = scan(path, known)
        if not violations:
            continue
        total += len(violations)
        print(f"{path}: {len(violations)} hardcoded value(s)")
        if not args.quiet:
            for number, value, line in violations:
                snippet = line if len(line) <= 90 else line[:87] + "..."
                print(f"  {number:>4}  {value:<10} {snippet}")

    if total:
        print(
            f"\n{total} hardcoded value(s) across {len(files)} file(s). "
            "Replace with token references, or annotate the line with 'token-allow: <reason>'.",
            file=sys.stderr,
        )
        return 1
    print(f"clean: {len(files)} file(s) scanned, no hardcoded colors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
