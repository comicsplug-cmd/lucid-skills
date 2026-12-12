---
type: principle
---

# History Preserved

**A warehouse table that overwrites history destroys the record of what was believed at the time.**

A mutable source overwrites a status in place; the warehouse that copies it loses every earlier state and every decision made from one.

→ Model changing attributes as slowly changing dimensions with validity windows, not overwrites.

Stated by [Warehouse Modeling](../Warehouse Modeling.md).
Sourced from [dbt Docs: Snapshots](../Knowledge/Practitioner/dbt-snapshots.md).
