# Hierarchy and Layout

## The four levers, ranked by reliability

| Lever | Strength | Cost | Fails when |
|---|---|---|---|
| **Size** | Strongest, works at a glance | Consumes vertical space | Everything is large, so nothing is |
| **Weight** | Strong at small size deltas | Font must support the weight | The family has only one weight |
| **Space** | Very strong, and free | Requires restraint elsewhere | Used without grouping intent |
| **Color** | Weakest for hierarchy | Free | It is the only lever used — invisible in greyscale |

Use size and space first. Color as emphasis is the most common mistake: a screen whose hierarchy
depends on the accent color collapses for a color-blind user, in greyscale print, and in
forced-colors mode.

**Test:** desaturate the screen. If the reading order survives, hierarchy is structural. If it
becomes a flat grey field, the design is relying on color and must be rebuilt.

## Space as the primary tool

Proximity creates grouping more reliably than any border. Two rules:

1. **Space inside a group < space between groups.** A card with 16px padding inside a 32px gutter
   reads as one unit. Equal spacing everywhere reads as an undifferentiated list.
2. **Vary only two or three gap sizes per screen.** One gap size means no grouping; five means no
   system.

Vertical rhythm: pick a base (4px or 8px from the token scale) and let section spacing be a
multiple — commonly 2× the component gap, 4× between major sections.

## Grid

- **Content width.** Cap the reading column at roughly 60–75 characters. Beyond that, the eye loses
  the line return and re-reading costs comprehension.
- **Columns.** 12-column grids are for flexibility, not obligation. A settings page needs one
  column and a sidebar; forcing it into 12 columns adds alignment work and no value.
- **Asymmetry is fine.** A 2:1 split often reads better than 1:1 because it states which side
  matters.

## Optical versus mathematical alignment

Mathematical centering is the starting point; optical centering is the finish.

- Text in a circular button sits ~1px high when mathematically centered — nudge it down.
- A triangle or a play icon needs its bounding box shifted toward the flat side.
- Round shapes appear smaller than squares of equal area — oversize circles by ~2–3%.
- Right-aligned numbers: align the decimal or the last digit, not the box edge.

Record every optical nudge in a comment. An undocumented 2px offset becomes an unexplained
"why is this 14px" in six months.

## Responsive composition

Reflow, do not shrink. At each declared breakpoint decide explicitly:

| Pattern | Use when |
|---|---|
| **Stack** | Horizontal group becomes vertical; order preserved |
| **Collapse** | Secondary content moves behind a disclosure |
| **Reprioritise** | Order changes because the first item is no longer the most important |
| **Drop** | Content is genuinely optional at small sizes |
| **Scroll** | Only for a bounded set with a visible affordance — never hide the primary action |

Check at 320px width with 400% zoom: no horizontal scrolling, no clipped text, no overlapping
targets. That is the WCAG 1.4.10 reflow requirement and it is where most layouts break.

## Density

Choose one and be consistent:

- **Comfortable** — 44px+ row height, generous padding. Consumer, onboarding, marketing.
- **Compact** — 32px rows, tight padding. Admin tables, dashboards, power tools.

A screen that mixes both reads as two products glued together. If a table needs compact density
inside a comfortable page, reduce the *row* density only and keep the page rhythm intact.
