---
type: principle
---

# Assertions at the Boundary

**Contract checks run at the boundary, before downstream models consume the data.**

Checks downstream of consumption find violations after they have propagated into every derived table.

→ Assert shape and invariants on arrival; fail the load, not the downstream model.

Stated by [Data Contracts](../Data Contracts.md).
Sourced from [dbt Docs: Data Tests](../Knowledge/Standards/dbt-data-tests.md).
