---
type: component
domain: backend
---

# Concurrency Control

## Principles (5)

- [Conflict Response](Principles/Conflict Response.md)
- [Lost Update](Principles/Lost Update.md)
- [Orphaned Lock](Principles/Orphaned Lock.md)
- [Request Shape](Principles/Request Shape.md)

- [Little's Law](Principles/Little's Law.md)

## Knowledge

### Standards

- [HTTP Semantics](Knowledge/Standards/rfc9110.md)

### Practitioner

- [Hussein Nasser](Knowledge/Practitioner/husseinnasser.md)

- [Wikipedia: Little's Law](Knowledge/Practitioner/wikipedia-littles-law.md)

## Where this bends

The client sends the whole object back — field-level merging is then impossible and the conflict is unresolvable.

→ [Hussein Nasser](Knowledge/Practitioner/husseinnasser.md)
