---
type: component
domain: database
---

# Types

## Principles (5)

- [Currency Scale](Principles/Currency Scale.md)
- [Decimal Precision](Principles/Decimal Precision.md)
- [Filtered Field](Principles/Filtered Field.md)
- [Type Commitment](Principles/Type Commitment.md)
- [Zone](Principles/Zone.md)

## Knowledge

### Standards

- [PostgreSQL 19 documentation](Knowledge/Standards/pg-docs.md)

### Practitioner

- [Modern SQL](Knowledge/Practitioner/modernsql.md)

## Where this bends

The currency has no minor unit — a two-decimal column loses the yen, and a numeric with no scale loses the cent.

→ [Modern SQL](Knowledge/Practitioner/modernsql.md)
