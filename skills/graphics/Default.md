---
type: principle
priority: consult
---

# Default

**The average graphics program is a copied triangle demo with uniforms poked until the picture appears.**

The first graphics program that comes to mind is a copied triangle: shaders from a tutorial, numbers nudged until something appears, and no account of why the pipeline produced it. Name that default in one line before writing. Then name its well-known opposite — the from-scratch engine, every layer custom because libraries are for other people — and refuse both unless the case truly asks for one. The opposite is a default too: it could belong to any renderer, and it fails the same way. Move instead to a third answer from a fact of this case: what must be drawn, how often it changes, and where the bottleneck actually is. In this domain the loop is a `consult`: it binds where a choice is genuinely open, and where the standard pipeline shape fits the scene it passes silently. A renderer whose stages can each be explained is the goal; a picture produced by poking is the default wearing new clothes. Before showing the work, ask: could this be the answer to a different scene? Is this nudging numbers again? Can I say why it fits here in one sentence? If the third answer is no, move it.

## The default here

| Component | The default | The floor |
|---|---|---|
| [Pipeline](Pipeline/Pipeline.md) | Copied stages, purpose unknown | Coordinates to pixels in two managed parts
| [Shaders](Shaders/Shaders.md) | Shader code copied, contracts unread | Vertex transforms; fragment calculates final color
| [Geometry](Geometry/Geometry.md) | Attribute layouts guessed per draw call | Vertex attributes declared, hardware limits respected
| [Render Loop](Render Loop/Render Loop.md) | One frame drawn, then quit or freeze | Loop draws and handles input until told to stop
| [Context](Context/Context.md) | Window created before the library is ready | Initialize, configure version, then create
| [Textures](Textures/Textures.md) | Sampling defaults inherited blindly | Coordinates, wrapping and sampling declared
| [WebGL](WebGL/WebGL.md) | Assumed everywhere, incapable devices surprised | Capability checked; minimum mode where needed

→ Follow this principle first in every component of this domain: name the default in one line, refuse it and its well-known opposite, and move toward a fact of this case, with a one-sentence reason for every consequential choice.

Stated by [Graphics](SKILL.md).
