---
id: form-semantics
component: forms
domain: web
summary: Use the input type and autocomplete token that describe the data, and validate on blur rather than on every keystroke.
load_when: Building or fixing a form — "the error message appears while I'm still typing" or "the browser won't autofill my address".
bends_when: the input has no type that describes it — a searchable country list or a currency amount has no native control, and the ARIA work is the cost
sources: [mdn, wcag22, webaim, css-tricks]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**The input type is a contract with the keyboard and the password manager.** Email and tel select a mobile keyboard; autocomplete tokens let the browser fill a form in one tap, while `autocomplete="off"` breaks that. → Choose the type and token that describe the data before styling the field.

**Validating before the first blur punishes composition.** An error on the first keystroke fires mid-IME for Japanese and Chinese input and tells the user they are wrong while they are still forming a word. → Validate on blur, then on input only after an error exists.

**An error in the DOM is the only error a screen reader can hear.** Red text added visually, or a message left in `placeholder`, leaves the field unnamed or the failure unreported. → Tie the message with `aria-describedby`, set `aria-invalid`, and announce async errors in a live region.

**Where no native type describes the data, ARIA is the cost.** A searchable country list or a currency amount has no platform control, so the role, expanded state, active option and result count must be built and maintained. → Treat the custom control as a small component with its own keyboard and announcement contract.

## What good looks like

The right keyboard appears on mobile, autofill fills the whole form in one tap, and an error is announced once, tied to the field that caused it. Nothing is marked invalid while the user is still composing a value.

## How to

1. Pick the type: `email`, `tel`, `url`, `number`, `date`, `search`. Each changes the keyboard, and `type="number"` drops leading zeros — use `inputmode="numeric"` with `type="text"` for digit strings.
2. Add `autocomplete` tokens: `name`, `email`, `tel`, `street-address`, `postal-code`, `cc-number`, `one-time-code`, `current-password`, `new-password`. Without them the browser guesses, and guesses wrong.
3. Validate on blur first, then on submit. Re-validating on `input` after a field has already errored is fine; validating before the first blur is not.
4. Tie the message to the field: `aria-describedby` on the error element, `aria-invalid="true"` on the input, and the message in the DOM before it is needed.
5. Announce asynchronous errors through a live region — `aria-live="polite"` for field-level, `role="alert"` for a failed submit.
6. Handle IME composition: listen for `compositionstart`/`compositionend` and skip validation until composition ends, or a Japanese or Chinese user sees errors mid-word.
7. Submit with `<button type="submit">` inside a `<form>`, and let Enter work. A `<div>` with a click handler loses Enter, native validation and the password manager.

## Worked example

```html
<label for="email">Email</label>
<input id="email" name="email" type="email" autocomplete="email"
       aria-describedby="email-error" aria-invalid="false" required>
<p id="email-error" aria-live="polite"></p>
```

One element per job: the label names it, the type sets the keyboard, the token drives autofill, described-by ties the message.

## Variations

- **`novalidate`** on the form when you render your own messages; the native bubbles cannot be styled and disappear on blur.
- **Multi-step forms** need `autocomplete="section-blue shipping"` to keep two address blocks from overwriting each other.
- **`type="date"`** is inconsistent across browsers and locales; a text field with a date picker is often the better trade.
- **Server-side validation** stays authoritative — client validation is a courtesy that saves a round trip.

## Where this bends

Assumes an input type describes the data. A searchable country list has no native control, and the ARIA work is the cost. `wcag22`

## Signals you got it wrong

- `type="text"` with `autocomplete="off"` on a login form — the password manager stops working and the user retypes a password they cannot remember.
- An error that appears on the first keystroke and clears on the second.
- The error text is red but not in the DOM, so a screen reader announces nothing.
- `placeholder` used as the label, so the field is unnamed the moment typing starts.
- A submit handler on a `<div>` — Enter does nothing, and the form posts natively on the next attempt.
