---
type: principle
---

# Grain Declared

**Every warehouse table states its grain: what one row represents.**

Joining tables of unstated grain double-counts silently; the grain is the only promise a join can be checked against.

→ Write the grain in the table's declaration; a table without a stated grain has no safe join.

Stated by [Warehouse Modeling](../Warehouse Modeling.md).
Sourced from [Mode SQL Tutorial: Window Functions](../Knowledge/Practitioner/mode-window-functions.md).
