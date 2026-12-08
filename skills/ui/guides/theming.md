---
id: theming
component: theming
domain: ui
summary: Map semantic tokens per theme, and let components reference the meaning rather than the colour.
load_when: Adding dark mode or a second brand — "we built dark mode as a second stylesheet and now every component has two versions".
bends_when: the theme changes the type or the spacing, not only the colour — semantic tokens cover hue and leave the layout diverging per theme
sources: [dtcg, material, joshwcomeau]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## What good looks like

Components reference semantic tokens — `surface`, `text-muted`, `border-strong` — and a theme is a remapping of those tokens. Adding a third theme is a block of values, not a pass over every component.

## How to

1. Keep two layers: primitives (`blue-600`, `grey-100`) and semantics (`surface`, `text`, `accent`, `border`). Components consume semantics only; a component that names a primitive cannot be re-themed.
2. Build a theme by remapping semantics. Dark mode as component overrides is a second stylesheet that drifts from the first within a month.
3. Default to `prefers-color-scheme` and offer an explicit choice that persists. A toggle that resets on reload is worse than no toggle, because it promises memory it does not have.
4. Check contrast per theme independently. A colour that passes 4.5:1 on white frequently fails on near-black, and the failure is invisible to whoever built it.
5. Rework elevation for dark surfaces. Shadows disappear against black, so layering comes from surface lightness — a raised card is lighter, not shadowed.
6. Audit assets per theme: logos, illustrations, screenshots and transparent PNGs designed for white become invisible on dark.
7. Version the token set. A theme is an API for every product consuming it, and a renamed token is a breaking change.

## Worked example

```css
:root {
  --surface: var(--grey-50);
  --text: var(--grey-900);
  --border: var(--grey-200);
}
[data-theme="dark"] {
  --surface: var(--grey-950);
  --text: var(--grey-100);
  --border: var(--grey-800);
}
```

Three lines per theme, and every component follows.

## Variations

- **Brand variants** (a white-label product) multiply the token set rather than the component set — the whole point of the semantic layer.
- **High-contrast mode** is a third theme, not an accessibility afterthought; system colours (`Canvas`, `CanvasText`) handle it where forced colours are active.
- **User-generated themes** need contrast validation at save time, or the product ships an unreadable option.
- **Token formats** (DTCG) let the same set generate CSS, iOS and Android values from one source.

## Where this bends

Assumes the theme changes colour only. Where type or spacing differ per theme, semantic colour tokens leave the
layout diverging with nothing to catch it. `dtcg`

## Signals you got it wrong

- A `.dark .card { background: #1a1a1a }` rule for every component.
- A theme toggle that does not survive a reload, or survives in one tab and not the next.
- Dark mode shipped with two components still on white backgrounds.
- Contrast checked on the light theme only, then declared accessible.
- A brand variant implemented by copying the stylesheet.
