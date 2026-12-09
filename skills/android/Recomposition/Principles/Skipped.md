---
type: principle
---

# Skipped

**A composable is skipped only when Compose can prove its inputs are unchanged.**

An unstable parameter removes that proof, so everything taking it recomposes.

→ Make parameters stable and mark collections honestly, so skippability is a property of the types rather than a hope.

Stated by [Recomposition](../Recomposition.md).
