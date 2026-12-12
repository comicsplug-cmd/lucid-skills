---
type: principle
---

# Reusable Units

**Modularity is units a caller can reuse without importing their context.**

A unit that only works inside its original caller exports its internals as obligations; every reuse pays them again.

→ Reuse a unit across callers, or copy it into the caller that owns its context.

Stated by [Structure and Decomposition](../Structure and Decomposition.md).
Sourced from [Exercism Python: Functions](../Knowledge/Practitioner/exercism-functions.md).
