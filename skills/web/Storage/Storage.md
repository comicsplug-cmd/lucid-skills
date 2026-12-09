---
type: component
domain: web
---

# Storage

## Principles (4)

- [Client Secret](Principles/Client Secret.md)
- [Client Store](Principles/Client Store.md)
- [Eviction](Principles/Eviction.md)
- [Reader Value](Principles/Reader Value.md)

## Knowledge

### Standards

- [MDN Web Docs](Knowledge/Standards/mdn.md)
- [web.dev](Knowledge/Standards/webdev.md)

### Practitioner

- [Jake Archibald](Knowledge/Practitioner/jake-archibald.md)
- [CSS-Tricks](Knowledge/Practitioner/css-tricks.md)

## Where this bends

The value must be readable on the server — localStorage is invisible to the request, and the choice is a cookie or a round trip.

→ [Jake Archibald](Knowledge/Practitioner/jake-archibald.md), [CSS-Tricks](Knowledge/Practitioner/css-tricks.md)
