---
type: principle
---

# Declared Sources

**External data enters the pipeline through declared sources, never by reaching into a source system mid-model.**

Undeclared reads hide lineage: nobody can list what a model depends on, so nobody can say what breaks when a source changes.

→ Declare every external table as a source with its owner; read through the declaration.

Stated by [Ingestion](../Ingestion.md).
Sourced from [dbt Docs: Sources](../Knowledge/Standards/dbt-sources.md).
