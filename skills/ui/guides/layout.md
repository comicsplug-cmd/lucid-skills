---
id: layout
domain: ui
summary: A spacing scale and a grid, so alignment is arithmetic rather than judgement.
load_when: Laying out a screen, or spacing looks arbitrary and nothing lines up.
sources: [material, refactoring-ui]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## What good looks like

All spacing comes from one scale, columns align to a grid at every breakpoint, and the layout holds at
320px, 768px, and 1440px without a separate design for each.

## How to

1. **Use one spacing scale, in fours.** 4, 8, 12, 16, 24, 32, 48, 64. An arbitrary 13px cannot be reused or
   remembered, and it is how layouts drift.
2. **Space between groups, not around items.** Padding inside a card and margin between cards should
   differ by a clear step, so the grouping reads without borders.
3. **Define breakpoints by content, not by device.** Add a breakpoint where the layout breaks — when
   the line length exceeds ~75 characters, or a row stops fitting — rather than at a popular phone
   width.
4. **Make one column the source of truth.** A 12-column grid, or a simpler max-width container plus
   `grid-template-columns: repeat(auto-fit, minmax(...))`. Either is fine; two competing grids is not.
5. **Design the narrowest case first.** The 320px layout is the constraint; the wide layout is the
   one with room to spare. Starting wide produces layouts that only work wide.
6. **Let content set height.** Fixed heights on containers holding text break the moment the user
   increases the system font size or the copy is translated.

## Worked example

```
--space-1: 4px;  --space-2: 8px;   --space-3: 12px;
--space-4: 16px; --space-5: 24px;  --space-6: 32px;

.card       { padding: var(--space-4); }
.card + .card { margin-top: var(--space-5); }   /* one step up: grouping */
.stack > *  { margin-bottom: var(--space-2); }  /* within a group */

.container  { max-width: 72rem; margin-inline: auto;
              padding-inline: var(--space-4); }
.grid       { display: grid; gap: var(--space-5);
              grid-template-columns: repeat(auto-fit, minmax(18rem, 1fr)); }
```

`auto-fit` with a minimum column width removes most hand-written breakpoints, because the grid decides
when to reflow.

## Variations

- **Dashboards** — a 12-column grid with named spans is worth the ceremony; auto-fit produces ragged
  rows when widgets differ in importance.
- **Mobile native** — 4dp grid, 16dp screen margins, and platform navigation insets. Ignoring insets
  puts content under the gesture bar.
- **Right-to-left** — use logical properties (`margin-inline`, `padding-inline`) so mirroring is free.
- **Print and email** — neither supports modern layout. A table-based fallback is still correct for
  email.

## Signals you got it wrong

- Spacing values that are not on the scale.
- A layout that needs horizontal scrolling at 320px.
- Fixed heights that clip when text is translated into German.
- Two containers with different max widths on the same page.
