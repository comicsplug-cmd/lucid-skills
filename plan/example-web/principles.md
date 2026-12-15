# Web — principles (laws per component)

Pilot slice: the components touched by the three example guides. Full law map for all 34 domains
is in [`../../PRINCIPLES.md`](../../PRINCIPLES.md). Each law below is the one a web practitioner
thinks with for that component; `Breaking it, on purpose` names when a deliberate break is a
design decision rather than a defect.

## Semantics

| Law | The law | Breaking it, on purpose |
|---|---|---|
| **Element** | Choose the element that already means what the content is, before styling or ARIA. | A card that is also a link: the design gives up something, not the semantics. |
| **Control Role** | A button changes state; a link changes location — the role follows the action. | A control that both navigates and acts is split into two controls, not one hybrid. |
| **Outline Headings** | Headings describe the document's structure, not the size of the type. | A visual rank that is not a heading is styled, not marked up as one. |

## Accessibility

| Law | The law | Breaking it, on purpose |
|---|---|---|
| **Native Element** | A native element arrives with its behaviour already implemented. | — (breaking it means rebuilding focus, keyboard, and announcement by hand) |
| **ARIA** | ARIA fills a gap; it does not add behaviour. | Where no native element exists, ARIA is the cost: role, states, key map, focus, announcement — built together. |
| **Scanner** | A scanner measures a fraction of compliance. | An automated pass is a floor; keyboard and screen-reader checks are the claim. |
| **Standard** | A checklist is an implementation aid, not the standard. | Cite the W3C criterion when a decision is disputed. |

## Form Semantics

| Law | The law | Breaking it, on purpose |
|---|---|---|
| **Input Type** | The input type is a contract with the keyboard and the password manager. | A custom mask for a value the platform already formats is allowed only when the platform's control cannot express it. |
| **First Blur** | Validating before the first blur punishes composition. | Validate on input only after a field already shows an error. |
| **Announced Error** | An error in the DOM is the only error a screen reader can hear. | A visual-only error state is never a design choice. |
| **Costly Role** | Where no native type describes the data, ARIA is the cost. | A searchable country list or currency input: build the role, states, keyboard map, and announcement contract. |

## Performance

| Law | The law | Breaking it, on purpose |
|---|---|---|
| **Thresholds** | Core Web Vitals thresholds are the budget: LCP ≤ 2.5 s, INP ≤ 200 ms, CLS ≤ 0.1 at p75. | A page whose job is not content (an internal tool, a kiosk) sets its own budget — stated, not assumed. |
| **Percentile** | The metric is the 75th percentile of real sessions. | A lab score reproduces; field data is the claim. |
| **Single Cause** | Each of the three metrics has one cause at a time. | — (find the element or handler before fixing) |
| **Tail** | An aggregate can be healthy while a device in the tail is not. | Split field data by device class and connection before concluding the page is fast. |
| **Budget Enforced** | A budget enforced in CI is the only one that holds. | — |

## Media

| Law | The law | Breaking it, on purpose |
|---|---|---|
| **Largest Element** | The largest element on the first screen arrives first. | A decorative hero that is not the LCP element stays lazy; the law is about the largest contentful element. |
| **Reserved Space** | Space reserved before the bytes arrive is what prevents layout shift. | — (width/height or aspect-ratio on every image) |
| **Sizing** | Resizing decoration is safe; resizing content destroys it. | Art direction for content images, not compression. |
| **Sizes Attribute** | `sizes` is the browser's instruction for what to download. | Set `sizes` to the layout's real slot width. |

## Two laws written out in full (the format)

### `Form Semantics` · **Announced Error**

```markdown
---
type: principle
name: Announced Error
component: Form Semantics
domain: web
---

# Announced Error

**An error in the DOM is the only error a screen reader can hear.**

Red text added visually, or a message left in a placeholder, leaves the field unnamed or the
failure unreported. The error has to exist as text, tied to the field it belongs to.

**How it guides.** Render the message next to the field, tie it with `aria-describedby`, set
`aria-invalid="true"` on the control, and use a live region for errors that arrive after a
request. Move focus to the first invalid field on submit.

**Breaking it, on purpose.** — A visual-only error is never a design decision; the only
legitimate break is a message that is purely decorative (a character counter), which is not
an error at all.

**Guides.** `forms/validate-on-blur`

**Sourced from** [WCAG 2.2 — 3.3.1 Error Identification](../../sources/standards/wcag-3-3-1.md)
```

### `Accessibility` · **Native Element**

```markdown
---
type: principle
name: Native Element
component: Accessibility
domain: web
---

# Native Element

**A native element arrives with its behaviour already implemented.**

Focus, keyboard activation, the accessible role, and the announcement come with `<button>`,
`<dialog>`, `<details>` — and have to be rebuilt, usually incompletely, for a `<div>`.

**How it guides.** Reach for the element that already means what the content is before adding
ARIA or a click handler. When no native element exists, ARIA is the cost, paid in full.

**Breaking it, on purpose.** A native control may be visually restyled beyond recognition —
the semantics stay, the look is free. Replacing the element with a `div` is not a restyle.

**Guides.** `ui-components/confirm-dialog` · `forms/validate-on-blur`

**Sourced from** [MDN: `<dialog>` element](../../sources/standards/mdn-dialog.md)
```
