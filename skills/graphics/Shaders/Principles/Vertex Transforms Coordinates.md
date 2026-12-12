---
type: principle
---

# Vertex Transforms Coordinates

**The vertex shader transforms 3D coordinates into different 3D coordinates.**

Each vertex enters singly and leaves transformed; position logic belongs to this stage alone.

→ Do per-vertex mathematics in the vertex shader; keep per-pixel work out of it.

Stated by [Shaders](../Shaders.md).
Sourced from [LearnOpenGL: Hello Triangle](../Knowledge/Practitioner/learnopengl-hello-triangle.md).
