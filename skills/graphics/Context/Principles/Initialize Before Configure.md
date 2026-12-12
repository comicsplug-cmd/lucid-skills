---
type: principle
---

# Initialize Before Configure

**GLFW is initialized before the window and its context are configured.**

We first initialize GLFW with glfwInit, after which we can configure GLFW; configuring an uninitialized library is undefined from the first call.

→ Initialize the windowing library first; only then set hints and create windows.

Stated by [Context](../Context.md).
Sourced from [LearnOpenGL: Hello Window](../Knowledge/Practitioner/learnopengl-hello-window.md).
