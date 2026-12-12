---
type: principle
---

# Stored Type Integrity

**Quality checks include whether values are stored in the type their meaning requires.**

A column that displays as numbers but is stored as text passes eyeball checks and fails every aggregate over it.

→ Test stored types, not just displayed values; numbers stored as text fail the load.

Stated by [Data Quality in Pipelines](../Data Quality in Pipelines.md).
Sourced from [Mode SQL Tutorial: SQL Data Types](../Knowledge/Practitioner/mode-sql-data-types.md).
