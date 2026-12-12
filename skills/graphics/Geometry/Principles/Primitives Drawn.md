---
type: principle
---

# Primitives Drawn

**Geometry is drawn as points, triangles, and line strips from vertex data.**

Draw calls name their primitive topology — GL_POINTS, GL_TRIANGLES, GL_LINE_STRIP; a wrong topology assembles right vertices into the wrong shapes.

→ Choose the primitive type that matches the assembled shape, not the buffer's raw order.

Stated by [Geometry](../Geometry.md).
Sourced from [LearnOpenGL: Hello Triangle](../Knowledge/Practitioner/learnopengl-hello-triangle.md).
