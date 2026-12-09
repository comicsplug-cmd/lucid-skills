---
type: component
domain: backend
---

# Concurrency Control

## Principles (4)

- [Conflict Response](Principles/Conflict Response.md)
- [Lost Update](Principles/Lost Update.md)
- [Orphaned Lock](Principles/Orphaned Lock.md)
- [Request Shape](Principles/Request Shape.md)

## Knowledge

### Standards

- [HTTP Semantics](Knowledge/Standards/rfc9110.md)

### Practitioner

- [Hussein Nasser](Knowledge/Practitioner/husseinnasser.md)

## Where this bends

The client sends the whole object back — field-level merging is then impossible and the conflict is unresolvable.

→ [Hussein Nasser](Knowledge/Practitioner/husseinnasser.md)
