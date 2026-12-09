---
id: layout
component: layout
domain: ui
summary: A spacing scale and a grid, so alignment is arithmetic rather than judgement.
load_when: Laying out a screen, or spacing looks arbitrary and nothing lines up — "nothing lines up".
bends_when: the content has no natural breakpoint — a data table or a code block forces horizontal scroll whatever the grid says
sources: [material, refactoring-ui, josh-flexbox]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**A scale turns spacing into arithmetic.** Values outside a scale cannot be reused or reviewed, so each becomes another decision. → Use one scale in fours for every gap.

**Proximity is the cheapest grouping cue.** A smaller gap inside a group and a larger one between groups says what belongs together without a border. → Make the two jobs different steps on the scale.

**A breakpoint should describe where the content breaks.** Device widths are guesses at that point; a line over seventy-five characters or a row that stops fitting is the observation. → Add breakpoints from content, not from devices.

**Two grids are two sources of truth.** When containers disagree about max width, alignment depends on which one the reader happens to be looking at. → Make one column system authoritative.

**Some content has no breakpoint.** A data table or code block is wider than the viewport at every width, so the grid gives way. → Give those elements their own horizontal scroll instead of shrinking the grid.

## What good looks like

All spacing comes from one scale, columns align to a grid, and the layout holds at 320px, 768px and
1440px without separate designs.

## How to

1. **Use one spacing scale in fours.** 4, 8, 12, 16, 24, 32, 48, 64. An arbitrary 13px cannot be reused,
   and layouts drift.
2. **Space between groups, not around items.** Padding inside a card and margin between cards should
   differ by a step, so grouping reads without borders.
3. **Define breakpoints by content, not by device.** Add a breakpoint where layout breaks — line length
   over ~75 chars, or a row that stops fitting — not at a phone width.
4. **Make one column the source of truth:** a 12-column grid, or a max-width container with
   `repeat(auto-fit, minmax(...))`. Two competing grids is not.
5. **Design the narrowest case first.** 320px is the constraint; starting wide produces layouts that only
   work wide.
6. **Let content set height.** Fixed heights on text containers break when font size increases or copy
   is translated.
7. **Teach axes, not properties.** Flexbox is an algorithm on a primary and cross axis:
   `justify-content` distributes the group, `align-items` positions individuals. Width and height are
   hypothetical; `min-width: 0` lets items shrink.

## Worked example

```
--space-1: 4px;  --space-2: 8px;   --space-3: 12px;
--space-4: 16px; --space-5: 24px;  --space-6: 32px;

.card       { padding: var(--space-4); }
.card + .card { margin-top: var(--space-5); }   /* one step up: grouping */

.container  { max-width: 72rem; margin-inline: auto; padding-inline: var(--space-4); }
.grid       { display: grid; gap: var(--space-5);
              grid-template-columns: repeat(auto-fit, minmax(18rem, 1fr)); }
```

`auto-fit` with a minimum column width removes most breakpoints: the grid decides when to reflow.

## Variations

- **Dashboards** — a 12-column grid with named spans is worth the ceremony; auto-fit produces ragged
  rows when widgets differ in importance.
- **Mobile native** — 4dp grid, 16dp screen margins, and platform navigation insets. Ignoring insets
  puts content under the gesture bar.
- **Right-to-left** — use logical properties so mirroring is free.
- **Print and email** — neither supports modern layout; email still needs a table fallback.

## Where this bends

Assumes the content breaks where the grid does. A data table or code block forces horizontal scroll whatever
the breakpoints say; the grid gives way. `refactoring-ui`

## Signals you got it wrong

- Spacing values that are not on the scale.
- A layout that needs horizontal scrolling at 320px.
- Two containers with different max widths on the same page.
