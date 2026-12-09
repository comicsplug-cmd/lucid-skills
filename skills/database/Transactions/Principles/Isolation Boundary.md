---
type: principle
---

# Isolation Boundary

**An isolation level cannot see outside its database.**

A check that spans an HTTP call or two services is invisible to every level, because no snapshot includes it.

→ Enforce that invariant with a constraint or a single owner, not a setting.

Stated by [Transactions](../Transactions.md).
