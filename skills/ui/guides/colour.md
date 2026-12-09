---
id: colour
component: colour
domain: ui
summary: Semantic names, a constrained palette, and contrast checked as a constraint rather than a preference.
load_when: Choosing colours, adding a theme, or a palette looks muddy — "the colours look cheap".
bends_when: the palette must carry meaning on a monochrome or forced-colours display — hue alone encodes nothing there, and the semantic names have to survive
sources: [material, dtcg, learnuidesign, joshwcomeau]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**A name outlives the value it names.** A token bound to appearance (`--blue-500`) breaks the moment
the brand shifts; a token bound to job (`--danger`) survives the shift. → Name by role, and let the
value move underneath without touching a consumer.

**Contrast is a relation, not a property.** A foreground has no ratio until a background is named,
so checking a colour in isolation checks nothing that will appear on screen. → Every ink token
declares its surface, and each pair is measured rather than eyeballed.

**A channel that can fail needs a second one.** Hue disappears in monochrome, forced colours,
sunlight, and for roughly one man in twelve. → Meaning carried by colour is paired with text,
icon, shape, or position — the semantic name survives the loss of the colour it was named for.

**A ramp is a system; a pile is a set.** Eight steps of one hue give every step a neighbour and a
direction. One-off colours give neither, so each new shade becomes another decision. → Build the
ramp first, then choose from it; the neutral ramp and semantic accents are part of the same system.

**Depth is read as lightness before it is read as shadow.** Surfaces that rise get lighter; inversion
destroys the cue and the screen reads as a photo negative. → Dark mode raises surfaces by
lightening them, not by running the palette backwards.

## What good looks like

Tokens named for their job — `surface`, `on-surface`, `danger` — rather than their appearance, a
palette small enough to hold in your head, and every foreground/background pair checked against a
contrast target rather than eyeballed.

## How to

1. **Name by role, not by colour.** `--colour-primary` outlives `--blue-500`. A rename from blue to teal
   should be one token change; with appearance-named tokens it is a find-and-replace.
2. **Build a ramp, not a pile.** One hue at 8–10 lightness steps, plus a neutral ramp, plus semantic
   accents. Material's tonal palettes are a worked example of the shape.
3. **Separate surface from ink.** Every background token needs a matching foreground token
   (`surface` / `on-surface`). This is what makes dark and high-contrast modes a token swap, not a second
   design.
4. **Check contrast as a constraint.** Body text 4.5:1, large text and UI boundaries 3:1. Treat it as
   a build-time check, not a review comment.
5. **Do not encode meaning in hue alone.** Error is not only red: pair it with an icon or a word. Around
   one in twelve men has a colour vision deficiency.
6. **Dark mode is not inverted.** Surfaces get lighter as they rise, not darker; saturation drops; pure
   black is too harsh.

## Worked example

```
:root {
  --surface:        #ffffff;
  --on-surface:     #1a1c1e;   /* 15.9:1 on surface */
  --surface-muted:  #f4f5f7;
  --on-surface-muted:#5a5f66;  /* 5.8:1 */
  --danger:         #b3261e;   /* 6.4:1 on white */
}
@media (prefers-color-scheme: dark) {
  :root {
    --surface:      #121417;
    --on-surface:   #e3e5e8;
  }
}
```

The dark block overrides tokens, not components; every component reading `--surface` is correct in both
modes.

## Variations

- **Brand-led palettes** — a brand colour is usually too saturated for large areas. Keep it for accents
  and derive a muted surface from it.
- **Charts** — categorical palettes need distinguishable lightness as well as hue, to survive greyscale
  and colour blindness. Material's tonal steps are a start.
- **Status colours** — four states is enough; a fifth is usually a shade of one of them.

## Where this bends

Assumes hue can carry meaning. On a monochrome or forced-colours display it encodes nothing, so the semantic
name has to survive the loss of the colour it was named for. `material`

## Signals you got it wrong

- Colour tokens named after hues.
- A component with `#3b82f6` in it.
- Dark mode that inverts the palette and looks like a photo negative.
- Error and success states distinguishable only by red versus green.
