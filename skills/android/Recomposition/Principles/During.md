---
type: principle
---

# During

**A value read during composition invalidates composition.**

An animated value read in a composable recomposes every frame; read in graphicsLayer it only redraws.

→ Read fast-changing values in the phase that uses them, so the draw phase absorbs the change.

Stated by [Recomposition](../Recomposition.md).
