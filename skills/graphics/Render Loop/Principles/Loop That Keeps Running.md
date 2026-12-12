---
type: principle
---

# Loop That Keeps Running

**The render loop keeps running until the window is told to stop.**

The while loop checks glfwWindowShouldClose each iteration; stopping is a condition tested every frame, not a timer.

→ Test the close condition at the top of every iteration; never loop unbounded past it.

Stated by [Render Loop](../Render Loop.md).
Sourced from [LearnOpenGL: Hello Window](../Knowledge/Practitioner/learnopengl-hello-window.md).
