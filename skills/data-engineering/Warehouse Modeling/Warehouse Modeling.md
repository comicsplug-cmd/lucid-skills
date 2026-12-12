---
type: component
domain: data-engineering
---

# Warehouse Modeling

## Principles (3)

- [Stored Types Are Real](Principles/Stored Types Are Real.md)
- [History Preserved](Principles/History Preserved.md)
- [Grain Declared](Principles/Grain Declared.md)

## Knowledge


### Standards

- [Mode SQL Tutorial: SQL Data Types](Knowledge/Standards/mode-sql-data-types.md)

### Practitioner

- [dbt Docs: Snapshots](Knowledge/Practitioner/dbt-snapshots.md)
- [Mode SQL Tutorial: Window Functions](Knowledge/Practitioner/mode-window-functions.md)

## Where this bends

A staging table that mirrors a source layout bends grain-declared; staging may copy the source grain, but it must say so in its name and die before anything downstream reads it as a model.

→ [dbt Docs: Snapshots](Knowledge/Practitioner/dbt-snapshots.md)

