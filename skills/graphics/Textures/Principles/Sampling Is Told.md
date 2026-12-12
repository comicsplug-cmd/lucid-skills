---
type: principle
---

# Sampling Is Told

**Texture sampling is specified by the program, per texture.**

Sampling behavior is a choice the program states; inherited defaults decide magnification and filtering silently.

→ Declare wrapping and filtering per texture; never inherit sampling behavior unexamined.

Stated by [Textures](../Textures.md).
Sourced from [LearnOpenGL: Textures](../Knowledge/Practitioner/learnopengl-textures.md).
