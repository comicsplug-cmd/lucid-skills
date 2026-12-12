---
type: component
domain: data-engineering
---

# Orchestration

## Principles (3)

- [Materialized Assets](Principles/Materialized Assets.md)
- [Explicit Graph](Principles/Explicit Graph.md)
- [Declared Schedules](Principles/Declared Schedules.md)

## Knowledge


### Standards

- [Dagster Docs: Assets](Knowledge/Standards/dagster-assets.md)

### Practitioner

- [Prefect Docs: Write and Run a Workflow](Knowledge/Practitioner/prefect-flows.md)

## Where this bends

An event-driven step with no schedule bends declared schedules; declare the trigger with the same explicitness a schedule gets, so the graph still reads top to bottom.

→ [Prefect Docs: Write and Run a Workflow](Knowledge/Practitioner/prefect-flows.md)

