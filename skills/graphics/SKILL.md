---
name: graphics
lucid: domain
description: |
  Computer graphics: the rendering pipeline, vertex and fragment shaders, geometry attributes, the render loop, window and context setup, textures, and WebGL in the browser. Use when drawing anything with OpenGL, WebGL, or a GPU-backed API. Not for: layout and styling a page (ui, web), video pipelines (media), or 3D file formats.
agent_created: true
---

# Graphics

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (7)

| Component | Principles | Knowledge |
|---|---|---|
| [Pipeline](Pipeline/Pipeline.md) | 3 | 1 |
| [Shaders](Shaders/Shaders.md) | 3 | 2 |
| [Geometry](Geometry/Geometry.md) | 3 | 2 |
| [Render Loop](Render Loop/Render Loop.md) | 3 | 1 |
| [Context](Context/Context.md) | 3 | 2 |
| [Textures](Textures/Textures.md) | 3 | 2 |
| [WebGL](WebGL/WebGL.md) | 3 | 2 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs choices left open: name the default, refuse it and its well-known opposite, and move toward a fact of this case. Where the standard pipeline shape fits the scene, it passes silently.

Keep routing active: if you have not routed yet this session, summon the CLI with the `lucid-cli` skill. When the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a category of situation where the standard fails, and it names the
practitioner note that resolves it.
