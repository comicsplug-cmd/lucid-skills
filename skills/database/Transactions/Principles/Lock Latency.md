---
type: principle
---

# Lock Latency

**A lock's duration is other people's latency.**

A transaction held across an HTTP call pins its rows for the duration of a network the database knows nothing about.

→ Keep transactions short and do external work outside them.

Stated by [Transactions](../Transactions.md).
