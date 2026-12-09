---
type: component
domain: web
---

# Offline

## Principles (4)

- [Cache Name](Principles/Cache Name.md)
- [Freshness Contract](Principles/Freshness Contract.md)
- [Stale Read](Principles/Stale Read.md)
- [Worker Update](Principles/Worker Update.md)

## Knowledge

### Standards

- [MDN Web Docs](Knowledge/Standards/mdn.md)
- [web.dev](Knowledge/Standards/webdev.md)
- [Baseline / web-features](Knowledge/Standards/baseline.md)

### Practitioner

- [Jake Archibald](Knowledge/Practitioner/jake-archibald.md)

## Where this bends

The data must be current — a cached read is a wrong answer, and the offline path has to refuse rather than serve yesterday's price.

→ [Jake Archibald](Knowledge/Practitioner/jake-archibald.md)
