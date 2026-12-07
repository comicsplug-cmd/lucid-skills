---
id: colour
component: colour
domain: ui
summary: Semantic names, a constrained palette, and contrast checked as a constraint rather than a preference.
load_when: Choosing colours, adding a theme, or a palette looks muddy — "the colours look cheap".
sources: [material, dtcg]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## What good looks like

Tokens named for their job — `surface`, `on-surface`, `danger` — rather than their appearance, a
palette small enough to hold in your head, and every foreground/background pair checked against a
contrast target rather than eyeballed.

## How to

1. **Name by role, not by colour.** `--colour-primary` outlives `--blue-500`. A rename from blue to
   teal should be one token change, and with appearance-named tokens it is a find-and-replace across
   the codebase.
2. **Build a ramp, not a pile.** One hue at 8–10 lightness steps, plus a neutral ramp, plus semantic
   accents. Material's tonal palettes are a worked example of the shape.
3. **Separate surface from ink.** Every background token needs a matching foreground token
   (`surface` / `on-surface`). This is what makes dark mode and high-contrast mode a token swap rather
   than a second design.
4. **Check contrast as a constraint.** Body text 4.5:1, large text and UI boundaries 3:1. Treat it as
   a build-time check, not a review comment.
5. **Do not encode meaning in hue alone.** Error is not only red: pair it with an icon or a word. Around
   one in twelve men has a colour vision deficiency, and red/green is the common pair.
6. **Dark mode is not inverted.** Surfaces get lighter as they rise, not darker; saturation drops; pure
   black is too harsh.

## Worked example

```
:root {
  --surface:        #ffffff;
  --on-surface:     #1a1c1e;   /* 15.9:1 on surface */
  --surface-muted:  #f4f5f7;
  --on-surface-muted:#5a5f66;  /* 5.8:1 on surface-muted */
  --danger:         #b3261e;   /* 6.4:1 on white */
}
@media (prefers-color-scheme: dark) {
  :root {
    --surface:      #121417;
    --on-surface:   #e3e5e8;
    --surface-muted:#1e2125;
  }
}
```

The dark block overrides tokens, not components. Every component that reads `--surface` is correct in
both modes without knowing a mode exists.

## Variations

- **Brand-led palettes** — a brand colour is usually too saturated for large areas. Keep it for accents
  and derive a muted surface from it.
- **Charts** — categorical palettes need distinguishable lightness as well as hue, to survive greyscale
  and colour blindness. Material's tonal steps are a start.
- **Status colours** — four states (success, warning, error, info) is enough. A fifth is usually a
  shade of one of the four.

## Signals you got it wrong

- Colour tokens named after hues.
- A component with `#3b82f6` in it.
- Dark mode that inverts the palette and looks like a photo negative.
- Error and success states distinguishable only by red versus green.
