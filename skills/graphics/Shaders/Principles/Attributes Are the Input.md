---
type: principle
---

# Attributes Are the Input

**Each vertex shader input variable is a vertex attribute, received straight from vertex data.**

The vertex shader receives its input straight from the vertex data; attribute declarations are the contract between CPU buffers and GPU stages.

→ Declare vertex attributes to match the buffer layout exactly, component for component.

Stated by [Shaders](../Shaders.md).
Sourced from [LearnOpenGL: Shaders](../Knowledge/Practitioner/learnopengl-shaders.md).
