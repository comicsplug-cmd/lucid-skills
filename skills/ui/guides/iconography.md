---
id: iconography
component: iconography
domain: ui
summary: One family on one grid, sized from the source, and labelled wherever the meaning is not universal.
load_when: Choosing or adding icons — "the toolbar looks like three different products".
bends_when: the icon stands for a concept with no picture — every candidate glyph is a metaphor from another domain, and the label is doing the work
sources: [material, hig, mobbin, smartpatterns]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**An icon is a recognition cue, not a definition.** A magnifier is understood everywhere because it has been learned everywhere; a new metaphor has no such history. → Use established glyphs for common actions and a label for the rest.

**A family is a set of shared assumptions.** Grid, stroke weight and corner radius are what make a row of icons read as one voice. → Pick one family and one grid.

**An icon scaled from a raster source loses its geometry.** The stroke blurs and the alignment breaks, so the icon stops matching its neighbours. → Draw on the source grid and export SVG with `currentColor`.

**Where a concept has no picture, the label carries the meaning.** Every candidate glyph is a metaphor borrowed from another domain, and readers hover to discover which one you chose. → Label the action and let the icon decorate it.

**Optical centre is not geometric centre.** A play triangle or a round button appears off-centre when placed by its bounding box. → Align by eye at the delivered size.

## What good looks like

A single icon family, drawn on a consistent grid, at two or three sizes, inheriting text colour. Every icon whose meaning is not universal carries a label or an accessible name.

## How to

1. Pick one family and stay in it. Outline and filled styles mixed in one toolbar read as two products stitched together.
2. Draw on a shared grid — 24px with a 2px stroke, or 20px with 1.5px — and scale from the source. Resizing a raster icon blurs the stroke and breaks the alignment.
3. Use icons for recognition, not for concepts. A magnifier means search everywhere; a stylised handshake means nothing anywhere.
4. Label anything ambiguous. An icon-only button needs an accessible name at minimum, and a tooltip where the meaning is not obvious to a new user.
5. Match stroke weight to the text beside it. A 2px icon next to 14px regular text looks heavier than the sentence it sits in.
6. Export as SVG using `currentColor`, so icons inherit the text colour and follow the theme without a second asset.
7. Align optically. A play triangle needs to sit slightly right of the geometric centre to look centred.

## Worked example

```html
<button aria-label="Search">
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
       aria-hidden="true"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>
</button>
```

The label names the action; the icon is decoration with a stable geometry.

## Variations

- **Filled icons at small sizes** read better below 16px, where a 1.5px stroke turns to mush — a deliberate second weight, not a mixed set.
- **Brand marks** are not icons: they keep their own colour, aspect ratio and clear space, and do not follow the stroke grid.
- **Custom icons** need a documented grid and a named owner, or the set drifts one asset at a time.
- **Animated icons** (a spinner, a check that draws itself) are motion, and follow the reduced-motion rule.

## Where this bends

Assumes the concept has a picture. Where it does not, every candidate glyph is a metaphor borrowed from another
domain, and the label is doing the work the icon claims to do. `hig`

## Signals you got it wrong

- Three stroke weights across one navigation bar.
- A 512px PNG rendered at 16px.
- An icon-only button with no accessible name, announced as "button".
- A custom metaphor invented for a common action, so users hover to find out what it does.
- Icons in a fixed grey that ignores the theme and disappears on dark.
