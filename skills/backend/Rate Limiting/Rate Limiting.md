---
type: component
domain: backend
---

# Rate Limiting

## Principles (4)

- [Limited Unit](Principles/Limited Unit.md)
- [Local Counter](Principles/Local Counter.md)
- [Retry Window](Principles/Retry Window.md)
- [Traffic Shape](Principles/Traffic Shape.md)

## Knowledge

### Standards

- [HTTP Semantics](Knowledge/Standards/rfc9110.md)

### Practitioner

- [ByteByteGo](Knowledge/Practitioner/bytebytego.md)

## Where this bends

The client is a legitimate batch job — a per-second limit turns an hour of work into a day.

→ [ByteByteGo](Knowledge/Practitioner/bytebytego.md)
