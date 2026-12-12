---
type: component
domain: graphics
---

# Render Loop

## Principles (3)

- [Keep Drawing Until Stopped](Principles/Keep Drawing Until Stopped.md)
- [Loop That Keeps Running](Principles/Loop That Keeps Running.md)
- [Swap and Poll Each Iteration](Principles/Swap and Poll Each Iteration.md)

## Knowledge


- [MDN: requestAnimationFrame()](Knowledge/Standards/mdn-requestanimationframe.md)

### Practitioner

- [LearnOpenGL: Hello Window](Knowledge/Practitioner/learnopengl-hello-window.md)

## Where this bends

A headless or one-shot renderer bends loop-until-stopped; it renders its frames deliberately and exits, with the loop's discipline compressed into a counted range.

→ [LearnOpenGL: Hello Window](Knowledge/Practitioner/learnopengl-hello-window.md)

