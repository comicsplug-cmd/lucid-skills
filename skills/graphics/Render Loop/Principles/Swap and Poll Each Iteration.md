---
type: principle
---

# Swap and Poll Each Iteration

**Each render iteration swaps buffers and polls events.**

while(!glfwWindowShouldClose(window)) { glfwSwapBuffers(window); glfwPollEvents(); } — skipping the swap stalls display, skipping the poll starves input.

→ Swap buffers and poll events on every iteration, in that order, without exception.

Stated by [Render Loop](../Render Loop.md).
Sourced from [LearnOpenGL: Hello Window](../Knowledge/Practitioner/learnopengl-hello-window.md).
