---
type: principle
---

# Depth Precision

**Depth precision concentrates near the near plane; stretching the far plane spends it on z-fighting.**

Depth values are greatly determined by the small z-values, giving large depth precision to objects close by — and a common visual artifact occurs when two planes are so closely aligned that the depth buffer does not have enough precision to figure out which shape is in front, so they continually switch order. The near-to-far ratio, not the vertex count, buys the artifact.

→ Push the near plane as far out as the scene allows instead of stretching the far plane for range the scene never uses.

Stated by [Pipeline](../Pipeline.md).
Sourced from [LearnOpenGL: Depth Testing](../Knowledge/Practitioner/learnopengl-depth-testing.md).
