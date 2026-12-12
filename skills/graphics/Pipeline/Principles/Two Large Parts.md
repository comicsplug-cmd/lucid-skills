---
type: principle
---

# Two Large Parts

**The graphics pipeline transforms 3D coordinates to 2D pixels in two large parts.**

The first part transforms 3D coordinates into 2D coordinates and the second transforms 2D coordinates into actual colored pixels; debugging knows which part owns a symptom.

→ Localize every visual bug to a pipeline part before touching code.

Stated by [Pipeline](../Pipeline.md).
Sourced from [LearnOpenGL: Hello Triangle](../Knowledge/Practitioner/learnopengl-hello-triangle.md).
