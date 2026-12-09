---
id: presentation
component: presentation
domain: web
summary: Keep specificity flat with layers, and make the theme a set of custom properties rather than a pile of overrides.
load_when: Styling a component that keeps losing to another rule, or theming a page — "my CSS is not applying and I don't know why".
bends_when: the styles are shipped by a third party — a widget's CSS arrives with its own specificity and layers cannot reach inside it
sources: [mdn, css-tricks, joshwcomeau, baseline]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**Layer order is decided before specificity.** An unlayered rule beats every layer regardless of how specific the layered selector is, which is why one stray unlayered stylesheet makes a layering scheme unreliable. → Declare the layer order up front and keep third-party CSS inside a layer.

**A custom property is a theming channel a component cannot close.** Styles from another origin cannot be reached by selector, but a property inherited from `:root` still crosses the boundary. → Put theme values in custom properties rather than in rules that must be overridden.

**A component's layout question is about its own width.** A card in a narrow sidebar and the same card in a wide column need different shapes, but a media query only knows how wide the window is. → Use container queries for anything appearing in more than one slot.

**New syntax has to degrade to ignored rules.** A browser that does not understand a layer or a container query skips the rule, so the usable layout must exist before the enhancement. → Ship the fallback first and guard the enhancement with `@supports`.

## What good looks like

A rule loses because of layer order or source order, and you can say which. Colours, spacing and radii come from custom properties, so a theme change is a handful of values rather than a search for hex codes. Components respond to their own width, not the viewport's.

## How to

1. Declare layers up front: `@layer reset, base, layout, components, utilities;`. Unlayered styles beat every layer, so keep third-party CSS inside one.
2. Keep selectors at one class. `:where()` wraps anything you want to contribute zero specificity, which is how a base style stays overridable.
3. Put the theme in custom properties on `:root`, and consume them in components. A component that names `--surface` works in both themes without a second rule.
4. Reach for container queries for anything that appears in more than one column: `container-type: inline-size`, then `@container (min-width: 30rem)`. Media queries answer "how wide is the window", which is rarely the question.
5. Use logical properties — `margin-inline`, `padding-block`, `inset-inline-start` — so RTL needs no separate stylesheet.
6. Guard new syntax with `@supports` and ship the fallback first. Cascade layers, `:has()` and container queries all degrade to ignored rules.
7. Keep one source of truth for scale: spacing and type steps as custom properties, referenced everywhere.

## Worked example

```css
@layer base, components;

@layer base {
  :where(button) { font: inherit; }
}

@layer components {
  .card {
    container-type: inline-size;
    padding: var(--space-4);
    border-inline-start: 2px solid var(--accent);
  }
  @container (min-width: 30rem) {
    .card { display: grid; grid-template-columns: 1fr 2fr; }
  }
}
```

The `.card` rule wins over `:where(button)` regardless of source order, because layers decide before specificity does.

## Variations

- **`!important`** reverses layer order — it is a tool for utilities and for overriding third-party CSS, not for winning an argument with your own stylesheet.
- **Shadow DOM** isolates styles entirely; custom properties still cross the boundary, which makes them the theming channel.
- **`@scope`** limits a rule to a subtree and is the newer alternative to BEM-style naming for large pages.
- **Print and forced-colours modes** ignore most colour work; `@media (forced-colors: active)` and system colours are the separate path.

## Where this bends

Assumes you own the stylesheet. A widget's CSS arrives with its own specificity, and `@layer` cannot reach inside it. `css-tricks`

## Signals you got it wrong

- A rule with four classes and an ID, added to beat one earlier rule.
- The same hex value in nine places, so dark mode is a find-and-replace.
- Component breakpoints written against the viewport, so the card looks right in the sidebar and wrong in the main column.
- `!important` appearing in component CSS rather than utility CSS.
- `margin-left` in a layout that is supposed to mirror under `dir="rtl"`.
