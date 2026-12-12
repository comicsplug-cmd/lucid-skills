---
type: principle
---

# Coordinates Zero to One

**Texture coordinates range from (0,0) to (1,1).**

Coordinates outside that range are the wrapping cases; inside it, every texel lookup is interpolation between declared endpoints.

→ Author UVs inside (0,0) to (1,1) unless wrapping is the intended effect.

Stated by [Textures](../Textures.md).
Sourced from [LearnOpenGL: Textures](../Knowledge/Practitioner/learnopengl-textures.md).
