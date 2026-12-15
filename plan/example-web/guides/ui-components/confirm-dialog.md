---
id: ui-components/confirm-dialog
title: Confirm before destroying
description: Ask before an irreversible action with a native modal dialog.
category: ui-components
principles: [Element, Native Element, ARIA]
baseline: "<dialog> Baseline Widely available · @starting-style and transition-behavior: allow-discrete Baseline 2024 · closedby Baseline 2025 (progressive enhancement)"
updated: 2026-12-15
---

# Confirm before destroying

Use a native modal `<dialog>` to confirm an irreversible action (delete, revoke, overwrite,
transfer). The browser supplies the top layer, focus containment, `Esc`, an inert background,
and the accessibility semantics; you supply the wording and the consequence.

## When to use

- The action cannot be undone or is expensive to reverse: delete, revoke access, transfer
  ownership, publish, overwrite.
- Leaving with unsaved changes.
- Not for: actions that can be undone — use Undo instead. Not for marketing popups or forms.

## Do this

1. Put the `<dialog>` in the HTML next to its trigger. Name it with `aria-labelledby` and
   describe the consequence with `aria-describedby`.
2. Open it with `showModal()` from the trigger. Never toggle the `open` attribute or a CSS class
   yourself — that produces a non-modal dialog with no focus containment and no backdrop.
3. Put the actions in `<form method="dialog">`. The clicked button's `value` becomes
   `dialog.returnValue` when the dialog closes.
4. Make the safe action first and focused (`autofocus`); the destructive action second.
5. Read `returnValue` in the `close` handler. `Esc` closes with `returnValue === ""` — treat
   empty as cancel. `showModal()` returns focus to the trigger on close; do not move it yourself.

```html
<button type="button" id="delete-project">Delete project…</button>

<dialog id="confirm-delete"
        aria-labelledby="confirm-delete-title"
        aria-describedby="confirm-delete-body">
  <h2 id="confirm-delete-title">Delete “Apollo”?</h2>
  <p id="confirm-delete-body">This removes 42 files and cannot be undone.</p>
  <form method="dialog">
    <button value="cancel" autofocus>Keep project</button>
    <button value="confirm" class="destructive">Delete permanently</button>
  </form>
</dialog>
```

```js
const dialog = document.querySelector('#confirm-delete');
const trigger = document.querySelector('#delete-project');

trigger.addEventListener('click', () => dialog.showModal());

dialog.addEventListener('close', () => {
  if (dialog.returnValue === 'confirm') deleteProject();
});
```

6. Animate entry and exit with `@starting-style`. While closed the dialog is `display: none` and
   not in the top layer, so `display` and `overlay` transition discretely.

```css
dialog {
  opacity: 0;
  translate: 0 0.5rem;
  transition:
    opacity .2s,
    translate .2s,
    display .2s allow-discrete,
    overlay .2s allow-discrete;
}
dialog[open] { opacity: 1; translate: 0 0; }

@starting-style {
  dialog[open] { opacity: 0; translate: 0 0.5rem; }
}

@media (prefers-reduced-motion: reduce) {
  dialog { transition: none; }
}
```

7. Light dismiss (click on the backdrop) is opt-in: add `closedby="any"` to the `<dialog>`
   (Baseline 2025). Only add it when dismissing is harmless. The default, `closerequest`, keeps
   `Esc` working; `closedby="none"` disables `Esc` too and needs a real reason.

## Pitfalls

- `<div class="modal">` + `aria-modal="true"` re-implements focus containment, `Esc`, the inert
  background, and the top layer — and usually gets one of them wrong. Use `<dialog>`.
- Toggling the `open` attribute gives a non-modal dialog: no backdrop, no focus containment, no
  `Esc`.
- `dialog.returnValue` is `""` after `Esc`; check for `'confirm'`, not for "not cancel".
- Autofocusing the destructive button means Enter-on-open destroys the thing. Focus the safe
  action.
- Calling `preventDefault()` on `cancel` traps `Esc`; only do it while a save is in flight, and
  then say why in the UI.
- Do not remove `:focus-visible` inside the dialog; focus is contained and must stay visible.

## Verify

- [ ] `Tab` cycles inside the dialog only; initial focus is on the safe action.
- [ ] `Esc` closes the dialog and nothing is deleted.
- [ ] After close, focus is back on the trigger button.
- [ ] Screen reader announces role "dialog" with the title and the consequence text.
- [ ] The page behind does not scroll or take clicks while open.
- [ ] With `prefers-reduced-motion: reduce`, no motion plays.
- [ ] Keyboard only: Enter on "Delete permanently" deletes once; Enter on "Keep project" cancels.
- [ ] DevTools accessibility tree shows the dialog as a modal with the accessible name.

## Sources

- [MDN: `<dialog>` element](../../sources/standards/mdn-dialog.md)
- [HTML Living Standard: the dialog element](https://html.spec.whatwg.org/multipage/interactive-elements.html#the-dialog-element)
