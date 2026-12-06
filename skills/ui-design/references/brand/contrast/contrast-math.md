# Contrast Math

## The formula

WCAG 2.x defines contrast as a ratio of relative luminance:

```
L = 0.2126 * R + 0.7152 * G + 0.0722 * B        (linearized channels)
ratio = (L_lighter + 0.05) / (L_darker + 0.05)
```

Each sRGB channel `c` in 0–1 is linearized:

```
c_lin = c / 12.92                     if c <= 0.04045
c_lin = ((c + 0.055) / 1.055) ^ 2.4   otherwise
```

Implemented in `scripts/colorlib.py`. The 0.05 offset is why the ratio is bounded: identical
colors give 1.0, black on white gives 21.0, and nothing exceeds it.

## Verified reference values

Computed by `scripts/colorlib.py` and asserted in `tests/test_brand.py`:

| Pair | Ratio | Threshold | Verdict |
|---|---|---|---|
| `#000000` on `#ffffff` | 21.00 | — | maximum possible |
| `#ffffff` on `#ffffff` | 1.00 | — | minimum possible |
| `#767676` on `#ffffff` | 4.54 | 4.5 body | pass, barely — the canonical "just passes" grey |
| `#111827` on `#ffffff` | 17.74 | 4.5 body | pass |
| `#374151` on `#ffffff` | 10.31 | 4.5 body | pass |
| `#4b5563` on `#ffffff` | 7.56 | 4.5 body | pass |
| `#6b7280` on `#ffffff` | 4.83 | 3.0 UI | pass |
| `#9ca3af` on `#ffffff` | 2.54 | 3.0 UI | **fail** |
| `#22c55e` on `#ffffff` | 2.28 | 4.5 body | **fail** |
| `#2563eb` on `#ffffff` | 5.17 | 4.5 body | pass |

Two lessons from that table:

1. **Perceived brightness is not luminance.** `#22c55e` reads as a vivid, clearly visible green and
   measures 2.28:1 — unusable for text, unusable for a 3:1 UI boundary. Green and cyan are the
   worst offenders because the human eye is most sensitive to green but luminance weights green
   heavily; a saturated green has high chroma and low luminance.
2. **Mid greys are traps.** `#9ca3af` looks like a reasonable border color and fails the 3:1
   component-boundary requirement. `#6b7280` is the nearest safe step.

## Thresholds

| Content | Ratio | Source |
|---|---|---|
| Body text | 4.5:1 | WCAG 2.2 SC 1.4.3 |
| Large text (≥ 24px, or ≥ 18.66px bold) | 3:1 | WCAG 2.2 SC 1.4.3 |
| UI component boundary, focus indicator, meaningful icon | 3:1 | WCAG 2.2 SC 1.4.11 |

WCAG 2.2 adds 1.4.11 for non-text contrast; it is the one most often missed, because a border that
is visible to the designer is often invisible to a low-vision user.

## Fixing a failure

In order of preference:

1. **Change the text color, not the background.** Moving `#9ca3af` to `#6b7280` fixes a border
   without touching the surface.
2. **Darken the hue, keep the identity.** `#22c55e` → `#15803d` keeps "green" and reaches 4.5:1.
   The brand's *hue* survives; only lightness moves.
3. **Use the color for a non-text role.** A brand green that cannot carry text can still be a
   large graphic or a background for dark text.
4. **Change the background.** Last resort, because it cascades into every other pair.

Never "fix" a failure by lowering the threshold in `contrast.pairs`. The threshold is the
requirement; the color is the variable.

## Cases this tool cannot check

- **Text over an image or gradient.** Sample the worst-case pixel behind the text and check that
  pair manually. Record the sampled value and mark the check as manual.
- **Translucent overlays.** Composite the overlay over its real backdrop first; the declared hex is
  not what the user sees.
- **State-dependent colors.** A disabled button, a hover state, a focus ring on a colored surface —
  each is a separate pair. Declare them.
- **Forced-colors mode.** The OS overrides your palette entirely. Verify the layout survives with
  colors replaced by system values.
