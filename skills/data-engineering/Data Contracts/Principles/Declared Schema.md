---
type: principle
---

# Declared Schema

**A dataset crossing a pipeline boundary carries a declared schema at that boundary.**

An undeclared schema is discovered by its consumers breaking; a declared one breaks at the boundary, in the open.

→ Declare columns and types where data crosses into your pipeline; undeclared columns do not exist downstream.

Stated by [Data Contracts](../Data Contracts.md).
Sourced from [dbt Docs: Sources](../Knowledge/Practitioner/dbt-sources.md).
