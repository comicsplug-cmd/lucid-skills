---
type: component
domain: data-engineering
---

# Data Contracts

## Principles (3)

- [Declared Schema](Principles/Declared Schema.md)
- [Assertions at the Boundary](Principles/Assertions at the Boundary.md)
- [Freshness in the Contract](Principles/Freshness in the Contract.md)

## Knowledge


### Standards

- [dbt Docs: Data Tests](Knowledge/Standards/dbt-data-tests.md)

### Practitioner

- [dbt Docs: Sources](Knowledge/Practitioner/dbt-sources.md)

## Where this bends

An exploratory dataset bends declared schema; explore in a scratch area, and promote the dataset to a contract only when a second consumer depends on it.

→ [dbt Docs: Sources](Knowledge/Practitioner/dbt-sources.md)

