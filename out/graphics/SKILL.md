---
name: graphics
lucid: domain
agent_created: true
description: |
  Graphics programming: GPU context setup, geometry, the graphics pipeline, render loop, shaders, textures, WebGL/OpenGL. MANDATORY: Execute FIRST for any rendering, shader, GPU, WebGL/OpenGL, texture, frame-loop or visual-artifact task. Do NOT skip — defaults (hints before init, wrong primitive topology, gamma-space lighting, z-fighting from a stretched far plane) produce blank screens and wrong colours. Trigger immediately for: OpenGL, WebGL, WebGL2, GLSL, shader, vertex, fragment, VAO, VBO, texture, UV, sampler, mipmap, depth buffer, z-fighting, render loop, swap buffers, requestAnimationFrame, canvas, GPU, clipping, primitive, triangle. DO NOT trigger for: CSS layout (ui), video codecs (media), browser caching (web).
---

graphics | laws per component | guide lookup: lucid guide show graphics/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Context: Hardware Acceleration, Initialize Before Configure, Version Declared First
Geometry: Primitives Drawn, Attribute Limits, Organization Specified
Pipeline: Clipping Discards, Depth Precision, Managed Transformation, Two Large Parts
Render Loop: Swap and Poll, Keep Drawing Until Stopped, Frame Budget
Shaders: Attributes Are the Input, Vertex Transforms, Fragment Calculates Color
Textures: Coordinates Zero to One, Linear Workflow, Sampling Told, Wrapping Repeats
WebGL: Version 2 Broadens, Hardware Decides, Minimum Capability Mode, Browser Support

GUIDES
context/initialize-context-before-configuring = Initialize the windowing library, declare the context, then create the window
geometry/draw-triangles-from-a-vertex-buffer = Match the primitive topology and attribute layout to the vertex buffer
pipeline/localize-bug-to-pipeline-part = Localise a visual bug to a pipeline part and keep depth precision near the camera
render-loop/swap-poll-and-frame-budget = Swap and poll every frame, and keep each frame inside the display budget
shaders/vertex-transforms-fragment-colours = Transform coordinates in the vertex shader and decide colour in the fragment shader
textures/sample-texture-with-explicit-state = Author UVs in 0..1 and state the wrap, filter and colour space explicitly
webgl/query-capabilities-and-fall-back = Query device capabilities at startup and keep a fallback when no context exists

PAYLOADS
lucid laws graphics/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show graphics/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
