---
type: principle
---

# Wrapping Repeats by Default

**Outside the texture range, OpenGL repeats the texture by default.**

The default behavior repeats the texture, ignoring the integer part of the coordinate; tiling-by-accident and tiling-by-design look identical until the design is read.

→ Set wrapping explicitly wherever coordinates leave the unit range, even to keep the repeat.

Stated by [Textures](../Textures.md).
Sourced from [LearnOpenGL: Textures](../Knowledge/Practitioner/learnopengl-textures.md).
