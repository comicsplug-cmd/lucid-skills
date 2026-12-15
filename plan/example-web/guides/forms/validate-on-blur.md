---
id: forms/validate-on-blur
title: Validate on blur, announce errors in the DOM
description: Validate after the first blur, show the error next to the field, and make it audible.
category: forms
principles: [Input Type, First Blur, Announced Error, Costly Role]
updated: 2026-12-15
---

# Validate on blur, announce errors in the DOM

A validation error is a message the user must be able to see, hear, and act on. Native input
types and autocomplete tokens do the first half of the work; the error contract does the rest.

## When to use

- Any form with validation, synchronous or async ("username taken").
- Not for: filtering or search-as-you-type — that is a query, not a form error.

## Do this

1. **Describe the field with the platform**: `type`, `required`, `inputmode`, and the right
   `autocomplete` token (`email`, `name`, `one-time-code`, `current-password`, `new-password`,
   `cc-number`…). A real `<label>` is the name; a placeholder is not.
2. **Add `novalidate` to the form** so the browser does not show its own bubbles, and own the
   error UI in the DOM.
3. **Validate on `blur` the first time.** After a field already shows an error, re-validate on
   `input` so the error clears as soon as it is fixed. Never validate on the first keystroke —
   it fires mid-IME composition and tells the user they are wrong while they are still typing.
4. **Put the error in the DOM next to the field**, tie it with `aria-describedby`, set
   `aria-invalid="true"`, and keep the message specific: what is wrong and what to do.
5. **On submit with errors**, move focus to the first invalid field so keyboard and screen
   reader users land on it.
6. **Validate on the server too.** The client check is UX; the server check is the contract.

```html
<form novalidate>
  <label for="email">Email</label>
  <input id="email" name="email" type="email" autocomplete="email"
         aria-describedby="email-error" required>
  <p id="email-error" class="error" hidden>Enter an email address, like name@example.com.</p>
  <button>Continue</button>
</form>
```

```js
const form = document.querySelector('form');
const email = form.elements.email;
const error = document.querySelector('#email-error');

function setError(message) {
  email.setAttribute('aria-invalid', message ? 'true' : 'false');
  error.textContent = message ?? '';
  error.hidden = !message;
}

function validateEmail() {
  if (email.validity.valueMissing) return setError('Enter an email address, like name@example.com.');
  if (email.validity.typeMismatch) return setError('That email is missing an @ or a domain.');
  setError('');
}

email.addEventListener('blur', validateEmail);
email.addEventListener('input', () => {
  if (email.getAttribute('aria-invalid') === 'true') validateEmail();
});

form.addEventListener('submit', (event) => {
  event.preventDefault();
  validateEmail();
  if (form.querySelector('[aria-invalid="true"]')) {
    form.querySelector('[aria-invalid="true"]').focus();
    return;
  }
  form.submit();
});
```

7. **Async errors go in a polite live region** so they are announced without moving focus:

```html
<p id="username-note" aria-live="polite"></p>
```

```js
async function checkUsername() {
  const taken = await fetch(`/api/username-taken?u=${encodeURIComponent(username.value)}`)
    .then((r) => r.json());
  username.setAttribute('aria-invalid', taken ? 'true' : 'false');
  document.querySelector('#username-note').textContent =
    taken ? 'That username is taken. Try another.' : '';
}
```

## Pitfalls

- Validating on the first keystroke fires during IME composition and punishes unfinished input.
- A red border with no DOM text is silent to screen readers.
- `placeholder` as the label vanishes on input and is announced inconsistently.
- `autocomplete="off"` breaks password managers and autofill; use the correct token instead.
- Native validation bubbles (when `novalidate` is missing) vanish on scroll and cannot be styled
  or translated.
- Clearing the field on error punishes the user; keep what they typed.

## Verify

- [ ] Type an invalid email and press `Tab`: the error appears and is announced (described by +
      `aria-invalid`).
- [ ] With the error visible, type a valid address: the error clears without another blur.
- [ ] Compose Japanese or Chinese in the field: no error appears while composing.
- [ ] Submit with errors: focus lands on the first invalid field.
- [ ] The async "taken" message is announced without moving focus.
- [ ] Password manager fills the email and password in one tap.
- [ ] With JavaScript disabled, the server returns the same errors rendered in HTML.

## Sources

- [MDN: Constraint validation](https://developer.mozilla.org/en-US/docs/Web/HTML/Constraint_validation)
- [MDN: `aria-describedby`](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Attributes/aria-describedby)
- [WCAG 2.2: Error Identification (3.3.1)](https://www.w3.org/WAI/WCAG22/Understanding/error-identification.html)
