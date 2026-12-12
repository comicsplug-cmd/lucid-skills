---
type: component
domain: data-engineering
---

# Data Quality in Pipelines

## Principles (3)

- [Assertions Every Run](Principles/Assertions Every Run.md)
- [Fail Before Consumers](Principles/Fail Before Consumers.md)
- [Stored Type Integrity](Principles/Stored Type Integrity.md)

## Knowledge


### Standards

- [dbt Docs: Data Tests](Knowledge/Standards/dbt-data-tests.md)

### Practitioner

- [Mode SQL Tutorial: SQL Data Types](Knowledge/Practitioner/mode-sql-data-types.md)

## Where this bends

A quality check that cannot be automated bends assertions-every-run; run it as a scheduled report with a named owner, and automate it when the second manual run happens.

→ [dbt Docs: Data Tests](Knowledge/Standards/dbt-data-tests.md)

