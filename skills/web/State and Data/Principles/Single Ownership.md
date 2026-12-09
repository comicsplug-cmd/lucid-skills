---
type: principle
---

# Single Ownership

**Every value has one owner, visible from where it is read.**

A value copied into two stores will disagree eventually, and the component reading the stale one wins the argument in production.

→ Assign ownership by who needs to read it and derive everything else.

Stated by [State and Data](../State and Data.md).
