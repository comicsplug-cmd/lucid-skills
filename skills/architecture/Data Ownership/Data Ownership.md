---
type: component
domain: architecture
---

# Data Ownership

## Principles (5)

- [Cross Join](Principles/Cross Join.md)
- [Derived Total](Principles/Derived Total.md)
- [Drift](Principles/Drift.md)
- [Single Writer](Principles/Single Writer.md)
- [Stated Lag](Principles/Stated Lag.md)

## Knowledge

### Standards

- [AWS Well-Architected Framework](Knowledge/Standards/aws-wa.md)

### Practitioner

- [StranglerFigApplication](Knowledge/Practitioner/fowler-strangler.md)

## Where this bends

The fact is a derived total — two writers recompute it and the last one wins with a different answer.

→ [StranglerFigApplication](Knowledge/Practitioner/fowler-strangler.md)
