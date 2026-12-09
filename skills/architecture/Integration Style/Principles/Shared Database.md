---
type: principle
---

# Shared Database

**A shared database is the strongest coupling available.**

Two services reading and writing the same tables share a schema and a transaction boundary, so neither can deploy alone.

→ Couple to a contract and draw the boundary where the transaction ends.

Stated by [Integration Style](../Integration Style.md).
