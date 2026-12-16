---
type: knowledge
kind: practitioner
url: https://cheatsheetseries.owasp.org/cheatsheets/DOM_based_XSS_Prevention_Cheat_Sheet.html
---

# OWASP: DOM-based XSS Prevention Cheat Sheet

DOM sinks need context-correct encoding, including URL composition.

<https://cheatsheetseries.owasp.org/cheatsheets/DOM_based_XSS_Prevention_Cheat_Sheet.html>

## Locator

> The HTML parser of the rendering context dictates how data is presented and laid out on the page and can be further broken down into the standard contexts of HTML, HTML attribute, URL, and CSS.
> — OWASP DOM based XSS Prevention Cheat Sheet

Cited by [Output Encoding](../../Output Encoding.md).
