---
type: knowledge
kind: example
url: https://webaim.org/standards/wcag/checklist
---

# Worked example: prefer the element that exists

```html
<dialog id="confirm">
  <form method="dialog">
    <h2>Delete 3 files?</h2>
    <button value="cancel">Cancel</button>
    <button value="delete" autofocus>Delete</button>
  </form>
</dialog>
<script>confirm.showModal()</script>
```

- `<dialog>` arrives with the role, the focus trap, Escape and the top layer.
  Where the platform has an element, use it before reaching for ARIA.
- Where it has none (a combobox, a grid, a date picker), implement the role,
  the states, the key map and focus management together: ARIA fills a gap, it
  does not add behaviour.
- Test with the keyboard and a screen reader; a scanner measures a fraction of
  compliance. Cite the W3C criterion when a decision is disputed.

<https://webaim.org/standards/wcag/checklist>

Cited by [Accessibility](../../Accessibility.md).
