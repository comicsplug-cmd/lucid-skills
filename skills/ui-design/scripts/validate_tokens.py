#!/usr/bin/env python3
"""Structural and coverage validation for a brand tokens.json file.

Dependency-free: implements the rules of templates/tokens.schema.json directly rather
than requiring a JSON Schema library. The schema file stays the human-readable
specification; this script is the executable check.

Usage:
    python validate_tokens.py brand/tokens.json
    python validate_tokens.py brand/tokens.json --quiet

Exit codes: 0 valid, 2 invalid.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from colorlib import ColorError, contrast_ratio  # noqa: E402

HEX_RE = re.compile(r"^#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{6})$")
REM_RE = re.compile(r"^\d*\.?\d+rem$")
LENGTH_RE = re.compile(r"^(0|\d*\.?\d+(rem|px|em))$")
SEMVER_RE = re.compile(r"^\d+\.\d+\.\d+$")

TOP_LEVEL = {"meta", "color", "typography", "space", "radius", "shadow", "motion",
             "breakpoint", "contrast"}
REQUIRED_TOP = ["meta", "color", "typography", "space", "radius", "contrast"]

COLOR_GROUPS = {
    "primitive": None,
    "surface": ["base", "raised", "sunken", "inverse"],
    "text": ["primary", "secondary", "muted", "inverse", "onBrand", "onDanger"],
    "border": ["subtle", "strong", "focus"],
    "action": ["primary", "primaryHover", "danger", "success", "warning", "info"],
}
RAMP_LABELS = {"50", "100", "200", "300", "400", "500", "600", "700", "800", "900"}
REQUIRED_SIZES = ["xs", "sm", "base", "lg", "xl", "2xl", "3xl"]
REQUIRED_WEIGHTS = ["regular", "medium", "semibold", "bold"]
REQUIRED_LINE_HEIGHTS = ["tight", "normal", "relaxed"]
REQUIRED_SPACE = ["0", "1", "2", "3", "4", "6", "8", "12", "16"]
REQUIRED_RADIUS = ["none", "sm", "md", "lg", "full"]


class Report:
    def __init__(self) -> None:
        self.errors: list[str] = []
        self.warnings: list[str] = []

    def error(self, message: str) -> None:
        self.errors.append(message)

    def warn(self, message: str) -> None:
        self.warnings.append(message)

    def require_keys(self, node: dict, keys: list[str], where: str) -> None:
        for key in keys:
            if key not in node:
                self.error(f"{where}: missing required key {key!r}")

    def check_hex_map(self, node: object, where: str) -> None:
        if not isinstance(node, dict):
            self.error(f"{where}: must be an object")
            return
        for key, value in node.items():
            if not isinstance(value, str) or not HEX_RE.match(value):
                self.error(f"{where}.{key}: not a hex color: {value!r}")


def validate(tokens: dict) -> Report:
    report = Report()
    if not isinstance(tokens, dict):
        report.error("root must be an object")
        return report

    report.require_keys(tokens, REQUIRED_TOP, "root")
    for key in tokens:
        if key not in TOP_LEVEL:
            report.warn(f"root: unexpected key {key!r} (allowed by schema? no)")

    # meta
    meta = tokens.get("meta")
    if isinstance(meta, dict):
        report.require_keys(meta, ["name", "version", "mode"], "meta")
        version = meta.get("version")
        if not isinstance(version, str) or not SEMVER_RE.match(version):
            report.error(f"meta.version: not semver: {version!r}")
        if meta.get("mode") not in {"scaffold", "ingested"}:
            report.error(f"meta.mode: must be 'scaffold' or 'ingested', got {meta.get('mode')!r}")
        ratio = meta.get("typeRatio")
        if ratio is not None and not (1.05 <= float(ratio) <= 1.45):
            report.error(f"meta.typeRatio: {ratio} outside 1.05..1.45")
    else:
        report.error("meta: must be an object")

    # color
    color = tokens.get("color")
    if isinstance(color, dict):
        for group, required in COLOR_GROUPS.items():
            if group not in color:
                report.error(f"color: missing group {group!r}")
                continue
            node = color[group]
            if group == "primitive":
                if not isinstance(node, dict) or not node:
                    report.error("color.primitive: must be a non-empty object")
                    continue
                for ramp_name, ramp in node.items():
                    if not isinstance(ramp, dict):
                        report.error(f"color.primitive.{ramp_name}: must be an object")
                        continue
                    if "500" not in ramp:
                        report.error(f"color.primitive.{ramp_name}: missing '500'")
                    for label, value in ramp.items():
                        if label not in RAMP_LABELS:
                            report.error(f"color.primitive.{ramp_name}: bad step {label!r}")
                        if not isinstance(value, str) or not HEX_RE.match(value):
                            report.error(f"color.primitive.{ramp_name}.{label}: not hex")
            else:
                assert required is not None
                report.require_keys(node if isinstance(node, dict) else {}, required, f"color.{group}")
                report.check_hex_map(node, f"color.{group}")
    else:
        report.error("color: must be an object")

    # typography
    typography = tokens.get("typography")
    if isinstance(typography, dict):
        family = typography.get("family")
        if not isinstance(family, dict):
            report.error("typography.family: must be an object")
        else:
            report.require_keys(family, ["sans", "mono"], "typography.family")
        size = typography.get("size")
        if not isinstance(size, dict):
            report.error("typography.size: must be an object")
        else:
            report.require_keys(size, REQUIRED_SIZES, "typography.size")
            for key, value in size.items():
                if not isinstance(value, str) or not REM_RE.match(value):
                    report.error(f"typography.size.{key}: must be rem, got {value!r}")
            base = size.get("base", "")
            if isinstance(base, str) and REM_RE.match(base) and float(base[:-3]) < 1.0:
                report.error("typography.size.base: below 1rem breaks the legibility floor")
        weight = typography.get("weight")
        if not isinstance(weight, dict):
            report.error("typography.weight: must be an object")
        else:
            report.require_keys(weight, REQUIRED_WEIGHTS, "typography.weight")
            for key, value in weight.items():
                if not isinstance(value, int) or not 100 <= value <= 900:
                    report.error(f"typography.weight.{key}: must be an integer 100..900")
        line_height = typography.get("lineHeight")
        if not isinstance(line_height, dict):
            report.error("typography.lineHeight: must be an object")
        else:
            report.require_keys(line_height, REQUIRED_LINE_HEIGHTS, "typography.lineHeight")
            for key, value in line_height.items():
                if not isinstance(value, (int, float)) or not 1.0 <= float(value) <= 2.5:
                    report.error(f"typography.lineHeight.{key}: must be a number 1.0..2.5")
    else:
        report.error("typography: must be an object")

    # space / radius
    for group, required in (("space", REQUIRED_SPACE), ("radius", REQUIRED_RADIUS)):
        node = tokens.get(group)
        if not isinstance(node, dict):
            report.error(f"{group}: must be an object")
            continue
        report.require_keys(node, required, group)
        for key, value in node.items():
            if not isinstance(value, str) or not LENGTH_RE.match(value):
                report.error(f"{group}.{key}: bad length {value!r}")

    # breakpoint / motion (optional)
    breakpoint = tokens.get("breakpoint")
    if breakpoint is not None:
        if not isinstance(breakpoint, dict):
            report.error("breakpoint: must be an object")
        else:
            for key, value in breakpoint.items():
                if not isinstance(value, str) or not re.match(r"^\d+px$", value):
                    report.error(f"breakpoint.{key}: must be px, got {value!r}")

    # contrast pairs + coverage
    contrast = tokens.get("contrast")
    declared_fg: set[str] = set()
    if not isinstance(contrast, dict):
        report.error("contrast: must be an object")
    else:
        pairs = contrast.get("pairs")
        if not isinstance(pairs, list) or not pairs:
            report.error("contrast.pairs: must be a non-empty list")
        else:
            for index, pair in enumerate(pairs):
                where = f"contrast.pairs[{index}]"
                if not isinstance(pair, dict):
                    report.error(f"{where}: must be an object")
                    continue
                report.require_keys(pair, ["fg", "bg", "usage"], where)
                for field in ("fg", "bg"):
                    ref = pair.get(field)
                    if not isinstance(ref, str):
                        report.error(f"{where}.{field}: must be a string")
                        continue
                    try:
                        resolve(tokens, ref)
                    except (KeyError, ColorError) as exc:
                        report.error(f"{where}.{field}: {exc}")
                minimum = pair.get("min")
                if minimum is not None and not 1.0 <= float(minimum) <= 21.0:
                    report.error(f"{where}.min: {minimum} outside 1.0..21.0")
                fg = pair.get("fg")
                if isinstance(fg, str):
                    declared_fg.add(fg)

            # Coverage: every semantic text color needs a declared pair.
            text_tokens = (tokens.get("color") or {}).get("text") or {}
            if isinstance(text_tokens, dict):
                for name in text_tokens:
                    path = f"color.text.{name}"
                    if path not in declared_fg:
                        report.error(
                            f"coverage: {path} has no declared contrast pair "
                            "(an undeclared foreground is an untested foreground)"
                        )

            # Sanity: verify the declared minimums are achievable at all.
            for pair in pairs:
                if not isinstance(pair, dict):
                    continue
                try:
                    ratio = contrast_ratio(
                        resolve(tokens, pair["fg"]), resolve(tokens, pair["bg"])
                    )
                except (KeyError, ColorError):
                    continue
                minimum = pair.get("min", 4.5)
                if ratio + 1e-9 < float(minimum):
                    report.warn(
                        f"{pair['fg']} on {pair['bg']}: {ratio:.2f} < {minimum} "
                        "(contrast_check.py will fail this)"
                    )
    return report


def resolve(tokens: dict, dotted: str) -> str:
    if dotted.startswith("#"):
        return dotted
    node: object = tokens
    for part in dotted.split("."):
        if not isinstance(node, dict) or part not in node:
            raise KeyError(f"cannot resolve {dotted!r}")
        node = node[part]
    if not isinstance(node, str):
        raise KeyError(f"cannot resolve {dotted!r}: not a value")
    return node


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Validate brand tokens structurally.")
    parser.add_argument("tokens", help="path to tokens.json")
    parser.add_argument("--quiet", action="store_true", help="errors only")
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

    report = validate(tokens)
    if not args.quiet:
        for warning in report.warnings:
            print(f"warning: {warning}", file=sys.stderr)
    if report.errors:
        print(f"{len(report.errors)} error(s) in {path}:", file=sys.stderr)
        for error in report.errors:
            print(f"  - {error}", file=sys.stderr)
        return 2
    print(f"{path}: valid ({len(report.warnings)} warning(s))")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
