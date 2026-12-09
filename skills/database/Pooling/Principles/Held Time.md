---
type: principle
---

# Held Time

**Held time matters more than checked-out time.**

A connection idle in a transaction pins a snapshot and blocks vacuum for everyone else.

→ Time out idle transactions and release connections around slow external calls.

Stated by [Pooling](../Pooling.md).
