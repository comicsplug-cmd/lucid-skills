---
type: component
domain: web
---

# Client Security

## Principles (4)

- [Header Policy](Principles/Header Policy.md)
- [Inline Policy](Principles/Inline Policy.md)
- [Origin Check](Principles/Origin Check.md)
- [Text Sink](Principles/Text Sink.md)

## Knowledge

### Standards

- [MDN Web Docs](Knowledge/Standards/mdn.md)
- [web.dev](Knowledge/Standards/webdev.md)
- [Baseline / web-features](Knowledge/Standards/baseline.md)

### Practitioner

- [PortSwigger Web Security Academy](Knowledge/Practitioner/portswigger.md)
- [CSS-Tricks](Knowledge/Practitioner/css-tricks.md)

## Where this bends

The policy must allow inline script — a legacy template or a third-party tag needs unsafe-inline, and the protection is gone for every sink.

→ [PortSwigger Web Security Academy](Knowledge/Practitioner/portswigger.md), [CSS-Tricks](Knowledge/Practitioner/css-tricks.md)
