---
type: principle
---

# Hidden Inside

**Callers of an abstraction never depend on its insides.**

Dependence on insides turns every internal change into a breaking change at every caller.

→ Change the inside freely; treat any caller knowledge of it as a leak to seal.

Stated by [Abstraction](../Abstraction.md).
Sourced from [CS50x Notes: Abstraction](../Knowledge/Practitioner/cs50-abstraction.md).
