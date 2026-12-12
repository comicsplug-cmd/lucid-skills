---
type: principle
---

# Version Declared First

**The context version and profile are declared before the window is created.**

Hints such as GLFW_CONTEXT_VERSION_MINOR 3 with GLFW_OPENGL_CORE_PROFILE must precede creation; the context cannot be renegotiated afterward.

→ Declare the context version and profile before creating the window that needs them.

Stated by [Context](../Context.md).
Sourced from [LearnOpenGL: Hello Window](../Knowledge/Practitioner/learnopengl-hello-window.md).
