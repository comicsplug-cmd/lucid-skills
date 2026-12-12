---
type: principle
---

# Keep Drawing Until Stopped

**An application keeps drawing images and handling user input until told to stop.**

A single drawn image followed by an immediate quit is a screenshot, not an application; the loop exists to keep drawing and handling input.

→ Run one continuous loop that draws and handles input until an explicit stop condition.

Stated by [Render Loop](../Render Loop.md).
Sourced from [LearnOpenGL: Hello Window](../Knowledge/Practitioner/learnopengl-hello-window.md).
