---
type: principle
---

# Attribute Limits Hardware

**Hardware limits vertex attributes, with at least 16 four-component attributes guaranteed.**

The maximum number of vertex attributes is limited by the hardware; OpenGL guarantees at least 16, and assuming more is a portability bug.

→ Count declared attributes against the guaranteed minimum before adding a new one.

Stated by [Geometry](../Geometry.md).
Sourced from [LearnOpenGL: Shaders](../Knowledge/Practitioner/learnopengl-shaders.md).
