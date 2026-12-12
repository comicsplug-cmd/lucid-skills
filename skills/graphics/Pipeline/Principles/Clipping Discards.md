---
type: principle
---

# Clipping Discards

**Clipping discards fragments outside the view, increasing performance.**

Work outside the view is discarded before the expensive fragment stage; geometry far off-screen costs transform, not shading.

→ Keep off-screen geometry cheap; let clipping earn the performance it promises.

Stated by [Pipeline](../Pipeline.md).
Sourced from [LearnOpenGL: Hello Triangle](../Knowledge/Practitioner/learnopengl-hello-triangle.md).
