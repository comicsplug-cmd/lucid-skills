---
type: component
domain: data-engineering
---

# Ingestion

## Principles (3)

- [Declared Sources](Principles/Declared Sources.md)
- [Bound Declared](Principles/Bound Declared.md)
- [Freshness Visible](Principles/Freshness Visible.md)

## Knowledge


### Standards

- [dbt Docs: Sources](Knowledge/Standards/dbt-sources.md)

### Practitioner

- [Apache Beam: Programming Guide](Knowledge/Practitioner/beam-programming-guide.md)

## Where this bends

A one-off extract written by hand bends declared sources; keep it one-off, label it with its date and its query, and never let a second run depend on it unnamed.

→ [dbt Docs: Sources](Knowledge/Standards/dbt-sources.md)

