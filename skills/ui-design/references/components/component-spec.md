# Component Specification

## Anatomy template

Specify every component with these fields. A spec missing a field produces an implementation
guess.

```
Component:       Button
Purpose:         Trigger an action. Not navigation — use a link for that.
Variants:        primary | secondary | ghost | danger
Sizes:           sm (32px) | md (40px) | lg (48px)   [visual height]
Hit area:        ≥ 44×44 CSS px at every size
Padding:         space.3 space.4  (sm: space.2 space.3)
Radius:          radius.md
Typography:      size.sm / weight.medium  (lg: size.base)
Icon gap:        space.2
Min width:       64px
Max width:       none; label truncates with a tooltip at 240px
```

## The state matrix

Every interactive component needs all of these. The last four are the ones that get skipped.

| State | Visual change | Notes |
|---|---|---|
| Default | `action.primary` fill, `text.onBrand` label | |
| Hover | `action.primaryHover` fill | Pointer only; must not be the only affordance |
| Focus-visible | 2px ring in `border.focus`, 2px offset | Must survive `overflow: hidden` — use `outline`, not `box-shadow` |
| Active / pressed | Darken one ramp step; optional 1px translate | Feedback within 100ms |
| Disabled | 40% opacity or `surface.sunken` fill, `text.muted` label | Keep 3:1 against its background where the label must be read |
| Loading | Label replaced by a spinner of fixed size; width locked | Never collapse width — the layout jump is worse than the wait |
| Error | `action.danger` border plus an icon and text | Color alone is not an error signal |
| **Empty** | Headline + one sentence + one action | A blank region reads as a bug |
| **Overflow** | Defined truncation, wrapping, or scroll | Decide before the data arrives |
| **Read-only** | Looks editable but is not; explains why | Different from disabled: read-only content is still selectable |

## Focus

- Use `:focus-visible`, not `:focus`. A mouse click should not leave a ring; a keyboard tab must.
- Ring: 2px solid `border.focus`, `outline-offset: 2px`. Against a colored surface, add a 1px white
  inner ring so the indicator survives on both light and dark backgrounds.
- Never `outline: none` without a replacement. That single line is the most common accessibility
  defect in existence.
- Group focus for composite widgets: one tab stop for a toolbar, arrow keys within.

## Disabled versus hidden

| Situation | Do |
|---|---|
| Action unavailable *now*, will become available | Disabled, with a visible reason |
| Action unavailable *to this user* | Do not render it. A disabled control communicates "you could, but not yet" — the wrong message for a permission boundary |
| Action needs more input first | Keep it enabled; validate on submit and explain. A disabled submit button with no explanation is a dead end |
| Destructive action | Enabled, with a confirmation that names the consequence |

## Variant rules

- Variants are **semantic**, not chromatic: `primary`, `secondary`, `ghost`, `danger`. A `blue`
  variant cannot survive a rebrand.
- Cap at four. A fifth variant usually means two components are being conflated.
- Every variant must be distinguishable without color: by weight, by border, or by fill.

## Composition rules

- **Nesting:** never place an interactive element inside another. A button in a link is invalid
  HTML and unclickable for keyboard users.
- **Density:** a component's internal spacing stays proportional to its size token, not to the
  surrounding page.
- **Alignment:** text baselines align across a row, not boxes. A row of mixed-size buttons aligns
  on the label baseline.
- **Grouping:** a set of related actions sits within `space.2`; separated from unrelated content by
  at least `space.6`.
