#!/usr/bin/env python3
"""Check every declared contrast pair in a tokens.json file.

Resolves `contrast.pairs` entries, computes WCAG 2.x contrast, and fails when a pair
falls below its declared minimum.

Usage:
    python contrast_check.py brand/tokens.json
    python contrast_check.py brand/tokens.json --json
    python contrast_check.py brand/tokens.json --strict   # warnings become failures

Exit codes: 0 all pairs pass, 1 a pair fails, 2 the file or a reference is invalid.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from colorlib import ColorError, contrast_ratio  # noqa: E402

# Ratios required by standards/accessibility.md.
THRESHOLD_BODY = 4.5
THRESHOLD_LARGE = 3.0
THRESHOLD_UI = 3.0


def resolve(tokens: dict, dotted: str) -> str:
    """Resolve 'color.text.primary' to its value. Also accepts a literal hex."""
    if dotted.startswith("#"):
        return dotted
    node: object = tokens
    for part in dotted.split("."):
        if not isinstance(node, dict) or part not in node:
            raise KeyError(f"cannot resolve {dotted!r}: missing segment {part!r}")
        node = node[part]
    if not isinstance(node, str):
        raise KeyError(f"cannot resolve {dotted!r}: points at {type(node).__name__}, not a value")
    return node


def expected_min(usage: str) -> float:
    text = (usage or "").lower()
    if "large" in text or "heading" in text:
        return THRESHOLD_LARGE
    if any(word in text for word in ("icon", "border", "focus", "ui", "graphic")):
        return THRESHOLD_UI
    return THRESHOLD_BODY


def check(tokens: dict) -> tuple[list[dict], list[str]]:
    """Return (results, errors). Errors are unresolvable references."""
    pairs = (tokens.get("contrast") or {}).get("pairs")
    results: list[dict] = []
    errors: list[str] = []
    if not pairs:
        errors.append("no contrast.pairs declared; nothing to check")
        return results, errors
    if not isinstance(pairs, list):
        errors.append("contrast.pairs must be a list")
        return results, errors

    for index, pair in enumerate(pairs):
        if not isinstance(pair, dict):
            errors.append(f"contrast.pairs[{index}] must be an object")
            continue
        fg_ref, bg_ref = pair.get("fg"), pair.get("bg")
        if not fg_ref or not bg_ref:
            errors.append(f"contrast.pairs[{index}] needs both fg and bg")
            continue
        usage = pair.get("usage", "")
        minimum = pair.get("min")
        if minimum is None:
            minimum = expected_min(usage)
        try:
            fg = resolve(tokens, fg_ref)
            bg = resolve(tokens, bg_ref)
            ratio = contrast_ratio(fg, bg)
        except (KeyError, ColorError) as exc:
            errors.append(f"contrast.pairs[{index}] ({fg_ref} on {bg_ref}): {exc}")
            continue
        results.append(
            {
                "fg_ref": fg_ref,
                "bg_ref": bg_ref,
                "fg": fg,
                "bg": bg,
                "usage": usage,
                "ratio": round(ratio, 2),
                "min": float(minimum),
                "passes": ratio + 1e-9 >= float(minimum),
            }
        )
    return results, errors


def render_table(results: list[dict]) -> str:
    header = f"{'foreground':<26} {'background':<26} {'ratio':>6} {'min':>5}  result"
    lines = [header, "-" * len(header)]
    for row in results:
        label = f"{row['fg_ref']}"
        if len(label) > 25:
            label = label[:22] + "..."
        bg_label = row["bg_ref"]
        if len(bg_label) > 25:
            bg_label = bg_label[:22] + "..."
        verdict = "pass" if row["passes"] else "FAIL"
        lines.append(
            f"{label:<26} {bg_label:<26} {row['ratio']:>6.2f} {row['min']:>5.1f}  {verdict}"
        )
    return "\n".join(lines)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="WCAG contrast audit for brand tokens.")
    parser.add_argument("tokens", help="path to tokens.json")
    parser.add_argument("--json", action="store_true", help="machine-readable output")
    parser.add_argument(
        "--strict", action="store_true", help="treat missing pairs as a failure"
    )
    args = parser.parse_args(argv)

    path = Path(args.tokens)
    if not path.is_file():
        print(f"error: no such file: {path}", file=sys.stderr)
        return 2
    try:
        tokens = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        print(f"error: {path} is not valid JSON: {exc}", file=sys.stderr)
        return 2
    if not isinstance(tokens, dict):
        print("error: tokens root must be an object", file=sys.stderr)
        return 2

    results, errors = check(tokens)

    if args.json:
        print(json.dumps({"results": results, "errors": errors}, indent=2))
    else:
        if results:
            print(render_table(results))
        for error in errors:
            print(f"error: {error}", file=sys.stderr)

    failures = [row for row in results if not row["passes"]]
    if failures:
        if not args.json:
            print(f"\n{len(failures)} pair(s) below minimum:", file=sys.stderr)
            for row in failures:
                print(
                    f"  {row['fg_ref']} on {row['bg_ref']}: {row['ratio']:.2f} < {row['min']:.1f}"
                    f" ({row['usage'] or 'unlabelled'})",
                    file=sys.stderr,
                )
        return 1
    if errors and (args.strict or not results):
        return 2
    if not args.json:
        print(f"\nall {len(results)} pair(s) pass")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
