---
type: component
domain: backend
---

# Async Delivery

## Principles (4)

- [Dead Letter](Principles/Dead Letter.md)
- [Delivery Semantics](Principles/Delivery Semantics.md)
- [Dual Write](Principles/Dual Write.md)
- [Per-Key Ordering](Principles/Per-Key Ordering.md)

## Knowledge

### Standards

- [HTTP Semantics](Knowledge/Standards/rfc9110.md)

### Practitioner

- [Pattern: Transactional outbox](Knowledge/Practitioner/outbox.md)

## Where this bends

The consumer must run exactly once — at-least-once delivery plus a non-idempotent handler is a duplicate every time.

→ [Pattern: Transactional outbox](Knowledge/Practitioner/outbox.md)
