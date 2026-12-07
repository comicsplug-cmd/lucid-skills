---
id: accessibility
component: accessibility
domain: web
summary: Build on native semantics first, then add ARIA only where the platform has no element.
load_when: Building a form, a custom control, a modal, or reviewing a page for compliance — "someone using a screen reader can't use it".
sources: [wcag22, mdn, wcag30, webaim-checklist]
verified: 2026-12-06
recheck_by: 2027-03-06
---

## What good looks like

The page works with a keyboard alone, a screen reader announces each control, and focus is visible and
never trapped.

## How to

1. Start with the element that does the job. `<button>`, `<a href>`, `<input type="date">` and
   `<dialog>` carry role, keyboard and focus behaviour; a clickable `<div>` carries none.
2. Use ARIA only to fill a gap the platform has. A wrong `role` overrides the real one.
3. Keyboard: reachable by Tab, operable by Enter or Space, in logical order (WCAG 2.1.1, 2.4.3).
4. Focus: visible (2.4.7), not obscured (2.4.11), and moved deliberately on modal open or route change.
5. Contrast: 4.5:1 for body text, 3:1 for large text and UI boundaries (1.4.3, 1.4.11). Touch targets
   24×24 CSS pixels (2.5.8).
6. Forms: a label per input, errors announced and tied to the field, nothing conveyed by colour alone
   (1.3.1, 3.3.1, 1.4.1).
7. Test with keyboard and screen reader before claiming compliance. A scanner catches about a third of
   failures, never the ones about meaning.
8. **Use a checklist to implement, not define the standard.** WebAIM's WCAG 2 checklist covers 2.0, 2.1
   and 2.2 criteria and says it is not the official standard. Check the W3C criterion when a decision
   is contested.

## Worked example

```html
<!-- looks like a button: no role, no keyboard, no focus -->
<div class="btn" onclick="save()">Save</div>

<!-- the platform already implements all of it -->
<button type="button" onclick="save()">Save</button>
```

The second is shorter and is focusable, keyboard-operable, and announced as a button.

## Variations

- **WCAG 2.2 is the current Recommendation**; cite it (e.g. "2.4.11"). **WCAG 3.0 is a Working Draft**
  (Sept 2026), not a standard.
- **Custom widgets** (combobox, date picker, tree) need the full authoring pattern: role, states, keyboard
  map, focus management. If the pattern is long, that is the argument for a tested library.
- **`<dialog>`** handles focus trapping and Escape for free; a hand-rolled modal reimplements both and
  usually forgets to restore focus on close.
- **Reduced motion**: honour `prefers-reduced-motion` for anything that moves more than a little.

## Signals you got it wrong

- A clickable `<div>` with `role="button"` and no `tabindex` — announced as a button, unreachable by
  keyboard.
- Focus outline removed globally in CSS — the page becomes unusable without a mouse.
- A modal that traps focus but never returns it — the user is stranded after closing.
- A scanner at zero reported as compliance — it tested contrast and alt attributes, not meaning.
