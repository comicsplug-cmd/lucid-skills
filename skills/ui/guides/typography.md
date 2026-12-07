---
id: typography
component: typography
domain: ui
summary: A short fixed scale, generous line height, and a line length you can measure.
load_when: Text looks cramped, uneven, or the interface reads as amateur — "the text looks cramped".
sources: [material, refactoring-ui]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## What good looks like

Five to seven type sizes, each with a job, used consistently. Body text sits between 45 and 75
characters per line at a line height around 1.5, and numbers line up in columns.

## How to

1. **Fix the scale and stop inventing.** A modular scale — 12, 14, 16, 20, 24, 32, 48 — with named
   roles (caption, body, title, display). An arbitrary 17px is a decision nobody can reuse.
2. **Set line height by size.** Body text 1.5–1.6; headings 1.1–1.25. Large type needs proportionally
   less leading, and one line-height value across the scale always looks wrong somewhere.
3. **Measure the line.** 45–75 characters is the comfortable range for prose. In CSS that is
   `max-width: 65ch`, not a pixel guess.
4. **Use weight for emphasis, not bold everywhere.** Two weights (400, 600) plus one for display is
   enough. Synthetic bold on a font without a real bold looks smeared.
5. **Use tabular figures for numbers.** `font-variant-numeric: tabular-nums` so columns of figures and
   updating timers do not jitter.
6. **Respect the platform's text scaling.** Layout must survive a 200% system font size; a fixed-height
   container with text in it is a bug waiting for a user who needs larger type.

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

Four sizes cover most interfaces. The fifth and sixth get added when a screen genuinely needs them,
not in advance.

## Variations

- **Data-dense tables** — smaller body text is acceptable if line height stays above 1.3 and rows have
  a clear divider. Nothing that must be read goes below 12px.
- **CJK and other scripts** — character-based scripts need more line height, not less, and letter
  spacing tricks do not transfer. Test with real content in the target script.
- **Display type** — tight tracking at large sizes is intentional; applying it to body text is not.
- **System fonts** — a system stack renders instantly and matches the platform. A webfont is a
  deliberate trade of speed for character, and needs a fallback metric match to avoid layout shift.

## Signals you got it wrong

- Eight distinct font sizes on one screen.
- Body text at 1.2 line height, which reads as a wall.
- Paragraphs that run the full width of a 1440px window.
- Bold applied to whole paragraphs for emphasis.
