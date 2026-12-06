#!/usr/bin/env python3
"""Scaffold a brand system into a target directory.

Writes tokens.json, guidelines.md, voice.md and logo/. Text colors are chosen
algorithmically against their surfaces, so the generated file passes the contrast
audit rather than needing a follow-up fix.

Usage:
    python scaffold_brand.py --target ./brand --name "Project"
    python scaffold_brand.py --target ./brand --name "Project" --primary "#0f766e"
    python scaffold_brand.py --target ./brand --name "Project" --force

Exit codes: 0 written, 2 invalid input or existing target, 1 I/O failure.
"""

from __future__ import annotations

import argparse
import json
import sys
from datetime import date
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from colorlib import (  # noqa: E402
    ColorError,
    contrast_ratio,
    normalise,
    ramp,
    readable_on,
)

# Templates live under templates/brand/, next to this skill — not at templates/ root.
# Dropping the `brand/` segment made every template lookup miss, so the scaffold
# silently emitted tokens.json and no guidelines/voice files, and the suite failed.
TEMPLATES = Path(__file__).resolve().parent.parent / "templates" / "brand"

NEUTRAL_RAMP = {
    "50": "#f9fafb",
    "100": "#f3f4f6",
    "200": "#e5e7eb",
    "300": "#d1d5db",
    "400": "#9ca3af",
    "500": "#6b7280",
    "600": "#4b5563",
    "700": "#374151",
    "800": "#1f2937",
    "900": "#111827",
}

INK = "#111827"
WHITE = "#ffffff"


def type_scale(ratio: float) -> dict[str, str]:
    """Sizes from xs to 4xl around a 1rem base."""
    steps = {"xs": -2, "sm": -1, "base": 0, "lg": 1, "xl": 2, "2xl": 3, "3xl": 4, "4xl": 5}
    out: dict[str, str] = {}
    for name, offset in steps.items():
        value = round(1.0 * (ratio ** offset), 3)
        out[name] = f"{value:g}rem"
    return out


def pick_action_primary(base: str, brand_ramp: dict[str, str]) -> tuple[str, str]:
    """Return (action_primary, note). Darken until readable text fits."""
    label = readable_on(base)
    if contrast_ratio(label, base) >= 4.5:
        return base, ""
    for step in ("600", "700", "800", "900"):
        candidate = brand_ramp[step]
        if contrast_ratio(readable_on(candidate), candidate) >= 4.5:
            return candidate, (
                f"action.primary uses step {step} ({candidate}) rather than the supplied "
                f"{base}: the supplied hue cannot carry readable label text at 4.5:1. "
                f"The supplied value is preserved at color.primitive.brand.500."
            )
    return brand_ramp["900"], "action.primary forced to step 900 to reach 4.5:1"


def pick_focus(base: str, brand_ramp: dict[str, str]) -> str:
    """Focus indicator needs 3:1 against the base surface."""
    for candidate in (base, brand_ramp["600"], brand_ramp["700"], brand_ramp["800"]):
        if contrast_ratio(candidate, "#ffffff") >= 3.0:
            return candidate
    return brand_ramp["900"]


def build_tokens(name: str, primary: str, font_sans: str, font_mono: str,
                 ratio: float) -> tuple[dict, str]:
    brand_ramp = ramp(primary)
    action_primary, note = pick_action_primary(primary, brand_ramp)
    focus = pick_focus(primary, brand_ramp)
    on_brand = readable_on(action_primary)

    tokens = {
        "meta": {
            "name": name,
            "version": "0.1.0",
            "mode": "scaffold",
            "generated": date.today().isoformat(),
            "typeRatio": ratio,
            "notes": note or "Scaffolded from a single primary color.",
        },
        "color": {
            "primitive": {"brand": brand_ramp, "neutral": NEUTRAL_RAMP},
            "surface": {
                "base": WHITE,
                "raised": "#f9fafb",
                "sunken": "#f3f4f6",
                "overlay": INK,
                "inverse": INK,
            },
            "text": {
                "primary": INK,
                "secondary": "#374151",
                "muted": "#4b5563",
                "inverse": "#f9fafb",
                "onBrand": on_brand,
                "onDanger": WHITE,
            },
            "border": {"subtle": "#e5e7eb", "strong": "#6b7280", "focus": focus},
            "action": {
                "primary": action_primary,
                "primaryHover": brand_ramp["600"] if action_primary != brand_ramp["600"] else brand_ramp["700"],
                "danger": "#b91c1c",
                "success": "#15803d",
                "warning": "#a16207",
                "info": "#1d4ed8",
            },
        },
        "typography": {
            "family": {"sans": font_sans, "mono": font_mono},
            "size": type_scale(ratio),
            "weight": {"regular": 400, "medium": 500, "semibold": 600, "bold": 700},
            "lineHeight": {"tight": 1.2, "normal": 1.5, "relaxed": 1.7},
        },
        "space": {
            "0": "0",
            "1": "0.25rem",
            "2": "0.5rem",
            "3": "0.75rem",
            "4": "1rem",
            "6": "1.5rem",
            "8": "2rem",
            "12": "3rem",
            "16": "4rem",
        },
        "radius": {"none": "0", "sm": "0.25rem", "md": "0.5rem", "lg": "1rem", "full": "9999px"},
        "shadow": {
            "sm": "0 1px 2px rgba(17, 24, 39, 0.06)",
            "md": "0 4px 12px rgba(17, 24, 39, 0.10)",
            "lg": "0 12px 32px rgba(17, 24, 39, 0.14)",
        },
        "motion": {
            "duration": {"fast": "120ms", "base": "200ms", "slow": "320ms"},
            "easing": {
                "standard": "cubic-bezier(0.2, 0, 0, 1)",
                "entrance": "cubic-bezier(0, 0, 0.2, 1)",
            },
        },
        "breakpoint": {"sm": "640px", "md": "768px", "lg": "1024px", "xl": "1280px"},
        "contrast": {
            "pairs": [
                {"fg": "color.text.primary", "bg": "color.surface.base", "usage": "body text on base surface", "min": 4.5},
                {"fg": "color.text.secondary", "bg": "color.surface.base", "usage": "secondary body text on base surface", "min": 4.5},
                {"fg": "color.text.muted", "bg": "color.surface.base", "usage": "muted body text on base surface", "min": 4.5},
                {"fg": "color.text.primary", "bg": "color.surface.raised", "usage": "body text on raised surface", "min": 4.5},
                {"fg": "color.text.primary", "bg": "color.surface.sunken", "usage": "body text on sunken surface", "min": 4.5},
                {"fg": "color.text.inverse", "bg": "color.surface.inverse", "usage": "body text on inverse surface", "min": 4.5},
                {"fg": "color.text.onBrand", "bg": "color.action.primary", "usage": "button label on primary action", "min": 4.5},
                {"fg": "color.text.onDanger", "bg": "color.action.danger", "usage": "button label on destructive action", "min": 4.5},
                {"fg": "color.border.focus", "bg": "color.surface.base", "usage": "focus indicator on base surface", "min": 3.0},
                {"fg": "color.border.strong", "bg": "color.surface.base", "usage": "ui component boundary on base surface", "min": 3.0},
            ]
        },
    }
    return tokens, note


def fill_template(path: Path, values: dict[str, str]) -> str:
    text = path.read_text(encoding="utf-8")
    for key, value in values.items():
        text = text.replace("{{" + key + "}}", value)
    return text


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Scaffold a brand system.")
    parser.add_argument("--target", required=True, help="target directory, e.g. ./brand")
    parser.add_argument("--name", required=True, help="project or product name")
    parser.add_argument("--primary", default="#2563eb", help="primary brand hex color")
    parser.add_argument("--font-sans", default="system-ui, -apple-system, Segoe UI, sans-serif")
    parser.add_argument("--font-mono", default="ui-monospace, Cascadia Code, Consolas, monospace")
    parser.add_argument("--ratio", type=float, default=1.2, help="type scale ratio (1.05-1.45)")
    parser.add_argument("--force", action="store_true", help="overwrite an existing tokens.json")
    args = parser.parse_args(argv)

    try:
        primary = normalise(args.primary)
    except ColorError as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 2
    if not 1.05 <= args.ratio <= 1.45:
        print("error: --ratio must be between 1.05 and 1.45", file=sys.stderr)
        return 2

    target = Path(args.target)
    tokens_path = target / "tokens.json"
    if tokens_path.exists() and not args.force:
        print(f"error: {tokens_path} already exists; pass --force to overwrite", file=sys.stderr)
        return 2

    tokens, note = build_tokens(args.name, primary, args.font_sans, args.font_mono, args.ratio)

    try:
        target.mkdir(parents=True, exist_ok=True)
        (target / "logo").mkdir(exist_ok=True)
        tokens_path.write_text(json.dumps(tokens, indent=2) + "\n", encoding="utf-8")

        values = {
            "PROJECT_NAME": args.name,
            "DATE": date.today().isoformat(),
            "PRIMARY": primary,
            "ACTION_PRIMARY": tokens["color"]["action"]["primary"],
            "TYPE_RATIO": f"{args.ratio:g}",
            "FONT_SANS": args.font_sans,
            "FONT_MONO": args.font_mono,
            "NOTES": note or "Scaffolded from a single primary color.",
        }
        for template_name, output_name in (
            ("guidelines.template.md", "guidelines.md"),
            ("voice.template.md", "voice.md"),
        ):
            template = TEMPLATES / template_name
            if template.is_file():
                (target / output_name).write_text(
                    fill_template(template, values), encoding="utf-8"
                )
        (target / "logo" / "README.md").write_text(
            "# Logo assets\n\n"
            "Place the approved logo files here. Record for each file: format, minimum size,\n"
            "clear space, permitted backgrounds, and the monochrome variant. Do not recolour the\n"
            "logo to fit a palette; use the approved variant.\n",
            encoding="utf-8",
        )
    except OSError as exc:
        print(f"error: cannot write to {target}: {exc}", file=sys.stderr)
        return 1

    print(f"brand written to {target}/")
    for name in ("tokens.json", "guidelines.md", "voice.md", "logo/"):
        print(f"  {name}")
    if note:
        print(f"\nnote: {note}")
    print("\nnext:")
    print(f"  python scripts/validate_tokens.py {tokens_path}")
    print(f"  python scripts/contrast_check.py {tokens_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
