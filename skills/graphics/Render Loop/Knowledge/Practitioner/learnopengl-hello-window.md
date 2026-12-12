---
type: knowledge
level: work
kind: practitioner
url: https://learnopengl.com/Getting-started/Hello-Window
---

# LearnOpenGL: Hello Window

LearnOpenGL on creating a window: initialize GLFW, configure context version hints, then create a render loop that keeps drawing and handling input until told to stop, swapping buffers and polling events each iteration.

<https://learnopengl.com/Getting-started/Hello-Window>

## Locator

> "we first initialize GLFW with glfwInit"
> — Creating a Window, LearnOpenGL

> "glfwWindowHint (GLFW_CONTEXT_VERSION_MAJOR, 3)"
> — Creating a Window, LearnOpenGL

> "We want the application to keep drawing images and handling user input until the program has been explicitly told to stop. For this reason we have to create a while loop, that we now call the render loop, that keeps on running until we tell GLFW to stop."
> — The Render Loop, LearnOpenGL

> "while(! glfwWindowShouldClose (window)) { glfwSwapBuffers (window); glfwPollEvents (); }"
> — The Render Loop, LearnOpenGL

Cited by [Render Loop](../../Render Loop.md).
