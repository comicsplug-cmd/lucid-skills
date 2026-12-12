---
type: principle
---

# Materialized Assets

**Each pipeline step materializes a named asset into persistent storage.**

A step whose output exists only in a job's memory has no recorded existence; downstream consumers cannot tell what was produced, when, or by which run.

→ Name every step's output as an asset and record its materialization.

Stated by [Orchestration](../Orchestration.md).
Sourced from [Dagster Docs: Assets](../Knowledge/Standards/dagster-assets.md).
