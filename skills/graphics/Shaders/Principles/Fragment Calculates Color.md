---
type: principle
---

# Fragment Calculates Color

**The fragment shader calculates the final color of a pixel, where advanced effects occur.**

The stage where all advanced effects occur works per fragment; effects needing per-pixel data belong here, not in the vertex stage.

→ Put lighting, shading and effects in the fragment shader, per pixel.

Stated by [Shaders](../Shaders.md).
Sourced from [LearnOpenGL: Hello Triangle](../Knowledge/Practitioner/learnopengl-hello-triangle.md).
