---
type: principle
---

# Managed Transformation

**Transforming 3D coordinates to 2D pixels is managed by the graphics pipeline, stage by stage.**

The process is managed by the pipeline, not by the application drawing pixels itself; the app supplies vertices and shaders, the pipeline does the transforming.

→ Feed the pipeline vertices and shaders; never hand-rasterize pixels the pipeline owns.

Stated by [Pipeline](../Pipeline.md).
Sourced from [LearnOpenGL: Hello Triangle](../Knowledge/Practitioner/learnopengl-hello-triangle.md).
