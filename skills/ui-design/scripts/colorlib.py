"""Small, dependency-free color utilities shared by the branding scripts.

Everything here operates on sRGB hex strings. No color-management library, because
the only question the brand system asks is "what is the WCAG contrast of this pair".
"""

from __future__ import annotations

import re

HEX_RE = re.compile(r"^#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{6})$")


class ColorError(ValueError):
    """Raised when a string is not a usable hex color."""


def normalise(value: str) -> str:
    """Expand #abc to #aabbcc and lowercase. Raises ColorError on bad input."""
    if not isinstance(value, str) or not HEX_RE.match(value.strip()):
        raise ColorError(f"not a hex color: {value!r}")
    text = value.strip().lower()
    if len(text) == 4:
        text = "#" + "".join(ch * 2 for ch in text[1:])
    return text


def to_rgb(value: str) -> tuple[int, int, int]:
    text = normalise(value)
    return int(text[1:3], 16), int(text[3:5], 16), int(text[5:7], 16)


def to_hex(rgb: tuple[int, int, int]) -> str:
    return "#" + "".join(f"{max(0, min(255, round(c))):02x}" for c in rgb)


def _channel_luminance(channel: int) -> float:
    c = channel / 255.0
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def relative_luminance(value: str) -> float:
    """WCAG 2.x relative luminance."""
    r, g, b = to_rgb(value)
    return (
        0.2126 * _channel_luminance(r)
        + 0.7152 * _channel_luminance(g)
        + 0.0722 * _channel_luminance(b)
    )


def contrast_ratio(foreground: str, background: str) -> float:
    """WCAG contrast ratio, always >= 1.0, order-independent."""
    a = relative_luminance(foreground)
    b = relative_luminance(background)
    lighter, darker = (a, b) if a >= b else (b, a)
    return (lighter + 0.05) / (darker + 0.05)


def mix(first: str, second: str, weight: float) -> str:
    """Linear sRGB mix. weight=0 -> first, weight=1 -> second."""
    if not 0.0 <= weight <= 1.0:
        raise ColorError("weight must be between 0 and 1")
    a, b = to_rgb(first), to_rgb(second)
    return to_hex(tuple(a[i] + (b[i] - a[i]) * weight for i in range(3)))


def tint(value: str, amount: float) -> str:
    """Mix toward white."""
    return mix(value, "#ffffff", amount)


def shade(value: str, amount: float) -> str:
    """Mix toward black."""
    return mix(value, "#000000", amount)


def readable_on(background: str, candidates: tuple[str, ...] = ("#ffffff", "#111827")) -> str:
    """Return the candidate with the highest contrast against the background."""
    best = candidates[0]
    best_ratio = 0.0
    for candidate in candidates:
        ratio = contrast_ratio(candidate, background)
        if ratio > best_ratio:
            best, best_ratio = candidate, ratio
    return best


def ramp(base: str, steps: int = 10) -> dict[str, str]:
    """Build a 50..900 ramp around a base color by mixing toward white then black."""
    if steps != 10:
        raise ColorError("only the 50..900 ramp (10 steps) is supported")
    labels = ["50", "100", "200", "300", "400", "500", "600", "700", "800", "900"]
    out: dict[str, str] = {}
    for index, label in enumerate(labels):
        position = index / (len(labels) - 1)  # 0.0 .. 1.0
        if position <= 0.5:
            out[label] = tint(base, (0.5 - position) * 1.7)
        else:
            out[label] = shade(base, (position - 0.5) * 1.7)
    out["500"] = normalise(base)
    return out
