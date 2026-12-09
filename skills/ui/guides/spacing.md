---
id: spacing
component: spacing
domain: ui
summary: Take every gap from one scale, and let proximity say what belongs together.
load_when: Laying out a screen or a component — "everything is the same distance apart so nothing reads as grouped".
bends_when: the design is dense by requirement — a trading screen or a data grid needs gaps below the scale, and the scale then stops being arithmetic
sources: [learnuidesign, material, refactoring-ui]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**A scale turns spacing into arithmetic a team can share.** A 37px gap cannot be reproduced or reviewed, while a step on a 4px scale can be named and reused. → Pull every gap from one scale so no value is someone's guess.

**Proximity is the cheapest way to say what belongs together.** The eye groups by distance before it reads a border, so a smaller gap inside and a larger gap between states the grouping for free. → Make the two jobs different steps and keep their ratio large enough to see.

**Density belongs to a surface, not to a designer.** A data table and a marketing section carry different amounts of information per pixel, so the same space reads as cramped in one and airy in the other. → Set density per surface by choosing different steps of the same tokens.

**Vertical spacing is what makes a page feel composed.** Sections tuned one at a time produce a rhythm that changes without reason; consistent steps make the page read as one document. → Apply the scale down the page as well as across it.

**A dense surface can exhaust the scale.** A trading screen needs gaps below the smallest step, at which point the scale stops being arithmetic and becomes a set of exceptions. → Keep the dense surface on its own lower scale rather than littering the shared one with exceptions.

## What good looks like

Every margin and padding is a step on one scale, so no gap is a number someone eyeballed. Space inside a group is visibly smaller than space between groups, and the grouping is legible before any border is drawn.

## How to

1. Fix one scale on a 4px base — 4, 8, 12, 16, 24, 32, 48, 64 — and use only those values. A 37px gap is a value nobody can reproduce or review.
2. Separate the two jobs: padding groups elements, margin separates groups. If a gap could be either, the visual grouping is ambiguous.
3. Let the ratio carry the meaning. 8px inside a card and 24px between cards reads as grouped; 16px for both reads as a list of unrelated boxes.
4. Set density per surface, not per designer: a data table wants 32px rows, a marketing section wants 64px. Same tokens, different steps.
5. Apply the scale vertically as well. Section spacing in consistent steps produces rhythm; ad-hoc values produce a page that feels assembled.
6. Pick one behaviour for fluid spacing. If the scale is responsive (`clamp`), make it responsive everywhere rather than on three sections.
7. Test with the longest content and the narrowest viewport. Spacing that works for three items usually breaks at thirty.

## Worked example

```
card padding        16px
gap between cards   24px
section padding     64px
label to field       4px
```

Four steps, four meanings — the reader can tell what belongs to what without a divider.

## Variations

- **Dense product UI** (tables, inspectors) runs on the lower half of the scale; the same tokens at the top half read as a marketing page.
- **Baseline grids** align text across columns at the cost of flexibility; worth it for editorial layouts, overkill for a dashboard.
- **Optical spacing** beats mathematical spacing next to large type and icons — a heading often needs less top margin than the scale says.
- **Nested containers** double their padding unless you decide which level owns the space; the inner one usually should not.

## Where this bends

Assumes the design is airy by choice. A trading screen or a data grid needs gaps below the scale, and the scale
then stops being arithmetic and becomes a set of exceptions. `learnuidesign`

## Signals you got it wrong

- Margins of 13px, 17px and 22px in the same component.
- Identical spacing inside and between groups, so the eye sees one undifferentiated block.
- A card with 16px padding inside another card with 16px padding, and 32px of dead space around the content.
- Vertical spacing that changes between sections because each was tuned in isolation.
- A layout that collapses when a label wraps to two lines.
