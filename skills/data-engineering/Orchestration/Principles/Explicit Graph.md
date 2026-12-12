---
type: principle
---

# Explicit Graph

**Dependencies between steps exist as an explicit graph the scheduler can see.**

Hidden dependencies — a step that waits for a file to appear — run in an order nobody declared and fail in ways nobody can replay.

→ Declare upstream steps for every step; a step never waits on a side effect.

Stated by [Orchestration](../Orchestration.md).
Sourced from [Prefect Docs: Write and Run a Workflow](../Knowledge/Practitioner/prefect-flows.md).
