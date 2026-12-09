---
id: typography
component: typography
domain: ui
summary: A short fixed scale, generous line height, and a line length you can measure.
load_when: Text looks cramped, uneven, or the interface reads as amateur — "the text looks cramped".
bends_when: the script is not Latin — line height, measure and the scale are calibrated for Latin lowercase, and all three need different values
sources: [material, refactoring-ui, learnuidesign]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**A scale makes every size a reusable decision.** An arbitrary 17px cannot be named or reused, while a role on a modular scale carries the same intent everywhere. → Fix a short scale with named roles and add sizes only when a screen needs them.

**Line height is a function of size, not a constant.** Large type carries proportionally less leading than body text, so one value across the scale is wrong somewhere. → Set leading per size band instead of once globally.

**A line has a comfortable length measured in characters.** Prose beyond roughly 75 characters makes the eye lose the start of the next line, so the limit is a reading fact rather than a style choice. → Constrain measure with `ch` units rather than pixels.

**Emphasis by weight beats emphasis by size.** A darker heavier label at 14px outranks a lighter grey one at 18px, so size is the last and crudest lever. → Spend weight and colour first and reach for size only when the others are exhausted.

**Latin calibration does not transfer to other scripts.** Devanagari and CJK carry different glyph heights and densities, so the line height, measure and scale tuned for Latin lowercase are wrong for them. → Recalibrate all three with real content in the target script.

## What good looks like

Five to seven type sizes, each with a job, used consistently. Body text sits between 45 and 75
characters per line at a line height around 1.5, and numbers line up in columns.

## How to

1. **Fix the scale and stop inventing.** A modular scale — 12, 14, 16, 20, 24, 32, 48 — with named
   roles (caption, body, title, display). An arbitrary 17px is a decision nobody can reuse.
2. **Set line height by size.** Body 1.5–1.6; headings 1.1–1.25. Large type needs proportionally less
   leading, and one value across the scale always looks wrong somewhere.
3. **Measure the line.** 45–75 characters is the comfortable range for prose. In CSS that is
   `max-width: 65ch`, not a pixel guess.
4. **Use weight for emphasis, not bold everywhere.** Two weights (400, 600) plus one for display is
   enough; synthetic bold looks smeared.
5. **Use tabular figures for numbers.** `font-variant-numeric: tabular-nums` so columns of figures and
   updating timers do not jitter.
6. **Respect the platform's text scaling.** Layout must survive a 200% system font size; a fixed-height
   container with text in it waits for the user who needs larger type.

## Worked example

```
:root {
  --text-caption: 0.75rem;  /* 12 */
  --text-body:    1rem;     /* 16 */
  --text-title:   1.25rem;  /* 20 */
  --text-display: 2rem;     /* 32 */
  --leading-body:  1.55;
  --leading-title: 1.2;
}
.prose { max-width: 65ch; line-height: var(--leading-body); }
.figure { font-variant-numeric: tabular-nums; }
```

Four sizes cover most interfaces; the fifth and sixth arrive when a screen needs them, not in advance.

## Variations

- **Data-dense tables** — smaller body text is acceptable if line height stays above 1.3 and rows have
  a clear divider. Nothing that must be read goes below 12px.
- **CJK and other scripts** — character-based scripts need more line height, not less, and
  letter-spacing tricks do not transfer. Test with real content.
- **Display type** — tight tracking at large sizes is intentional; applying it to body text is not.
- **System fonts** — a system stack renders instantly and matches the platform; a webfont trades speed
  for character and needs a fallback metric match.

## Where this bends

Assumes a Latin script. Line height, measure and the scale are calibrated for Latin lowercase; Devanagari needs all three changed. `material`

## Signals you got it wrong

- Eight distinct font sizes on one screen.
- Body text at 1.2 line height, which reads as a wall.
- Paragraphs running the full width of a 1440px window.
- Bold applied to whole paragraphs for emphasis.
