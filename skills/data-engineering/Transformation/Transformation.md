---
type: component
domain: data-engineering
---

# Transformation

## Principles (3)

- [Models as Queries](Principles/Models as Queries.md)
- [Lineage by Reference](Principles/Lineage by Reference.md)
- [Window Shape](Principles/Window Shape.md)

## Knowledge


### Standards

- [dbt Docs: Models](Knowledge/Standards/dbt-models.md)

### Practitioner

- [Mode SQL Tutorial: Window Functions](Knowledge/Practitioner/mode-window-functions.md)

## Where this bends

A transformation that must escape SQL bends models-as-queries; keep the escape in one named step at the edge, with the SQL models reading its output like any other source.

→ [Mode SQL Tutorial: Window Functions](Knowledge/Practitioner/mode-window-functions.md)

