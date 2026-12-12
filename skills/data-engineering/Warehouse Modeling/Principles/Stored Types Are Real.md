---
type: principle
---

# Stored Types Are Real

**A warehouse column's stored type is part of its meaning, not a display detail.**

Numbers stored as text look correct and aggregate wrong; the warehouse holds the stored form, so the stored form is the truth.

→ Store numbers as numbers; text that merely looks numeric is a defect to fix at ingestion.

Stated by [Warehouse Modeling](../Warehouse Modeling.md).
Sourced from [Mode SQL Tutorial: SQL Data Types](../Knowledge/Standards/mode-sql-data-types.md).
