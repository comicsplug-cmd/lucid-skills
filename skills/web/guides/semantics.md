---
id: semantics
component: semantics
domain: web
summary: Pick the element that already means what the content is, and let the platform supply the behaviour.
load_when: Choosing markup for a page region, a card, a control or a heading structure — "the screen reader reads the whole page as one long blob".
bends_when: the element exists and the styling is the requirement — a `button` cannot be a card, and the design has to give up something
sources: [mdn, wcag22, adrian-roselli, css-tricks]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**The element is chosen by what the content is.** A paragraph set in forty pixels is still a paragraph and a row of cards is a list; choosing by appearance empties the accessibility tree. → Pick the element before the stylesheet is written.

**A button and a link differ in what they do to the URL.** A control that changes location is a link; one that runs code in place is a button. Picking by look breaks keyboard and back-button behaviour. → Decide by the action, then style the choice.

**Headings form one outline, not a set of sizes.** Screen reader users jump by level, so a level chosen for font size produces an outline describing nothing. → Set level by nesting and style the level you need.

**Where the element and the design disagree, one of them gives.** A button cannot become a card without giving up either its semantics or the visual design, and adding a role to a div does not make it a button. → Decide which property the design is willing to lose before building it.

## What good looks like

The page still makes sense with CSS switched off. Headings form one outline a reader can jump through, landmarks divide the page into named regions, and every interactive control is an element that already carries keyboard behaviour.

## How to

1. Choose by content, not appearance. A row of cards is a `<ul>`; a paragraph set in 40px is still a `<p>`.
2. One `<h1>` naming the page, `<h2>` per section, `<h3>` inside those. Level follows nesting, never font size — style the level you need.
3. Landmarks once each: `<header>`, `<nav>`, `<main>`, `<aside>`, `<footer>`. A second `<nav>` needs a distinct `aria-label`.
4. `<button>` for an action, `<a href>` for a destination. A control that changes the URL is a link; one that runs code is a button.
5. `<ul>`, `<ol>` and `<dl>` for groups. Screen readers announce the item count, which is the reason to use them.
6. `<table>` with `<th scope>` for data. Grid layout is `<div>`s with CSS, not a table.
7. `<details>`/`<summary>` for disclosure, `<dialog>` for modals, `<figure>`/`<figcaption>` for captioned media.
8. `lang` on `<html>`, and again on any inline passage in another language — it changes pronunciation.

## Worked example

```html
<!-- a card that is one link: the heading carries it -->
<article>
  <h2><a href="/pricing">Pricing</a></h2>
  <p>Three tiers, billed yearly.</p>
</article>

<!-- three cards announced as three items, not three paragraphs -->
<ul class="cards">
  <li><a href="/pricing">Pricing</a></li>
  <li><a href="/docs">Docs</a></li>
</ul>
```

## Variations

- **Custom widgets** (combobox, tree, tablist) need an explicit role, state and key map. That length is the argument for a tested library rather than a hand-rolled one.
- **SVG icons** need `role="img"` and a `<title>`, or `aria-hidden="true"` when a visible label already names them.
- **`aria-label` on a `<div>`** does nothing without a role; the attribute is not a substitute for the element.
- **SPA route changes** do not move focus or announce anything. Semantic regions help only once you also manage focus.

## Where this bends

Assumes the element and the design agree. A `button` cannot be a card, so the design gives up something. `adrian-roselli`

## Signals you got it wrong

- Every element is a `<div>` with a class name — the accessibility tree is empty.
- Headings chosen for size, so the outline runs `h1, h4, h2`.
- A clickable `<div>` with `onclick` and no `tabindex` — unreachable by keyboard.
- Two `<nav>` elements, both announced as "navigation".
- `lang="en"` on a page that is mostly German, so the screen reader uses the wrong phoneme set.
