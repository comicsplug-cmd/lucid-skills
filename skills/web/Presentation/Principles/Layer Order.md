---
type: principle
---

# Layer Order

**Layer order is decided before specificity.**

An unlayered rule beats every layer regardless of how specific the layered selector is, which is why one stray unlayered stylesheet makes a layering scheme unreliable.

→ Declare the layer order up front and keep third-party CSS inside a layer.

Stated by [Presentation](../Presentation.md).
