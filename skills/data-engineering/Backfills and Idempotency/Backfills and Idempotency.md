---
type: component
domain: data-engineering
---

# Backfills and Idempotency

## Principles (3)

- [Rerun Safe](Principles/Rerun Safe.md)
- [Processed Window](Principles/Processed Window.md)
- [Backfill Bounded](Principles/Backfill Bounded.md)

## Knowledge


### Standards

- [dbt Docs: Incremental Models](Knowledge/Standards/dbt-incremental.md)

### Practitioner

- [dbt Docs: Snapshots](Knowledge/Practitioner/dbt-snapshots.md)

## Where this bends

A manual hotfix applied directly to warehouse rows bends rerun-safe; fix the upstream load and rerun it, or the next scheduled run silently reverts the fix.

→ [dbt Docs: Incremental Models](Knowledge/Standards/dbt-incremental.md)

