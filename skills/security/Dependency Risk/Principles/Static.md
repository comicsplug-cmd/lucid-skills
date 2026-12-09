---
type: principle
---

# Static

**Static reachability cannot see a call assembled at runtime.**

Reflection and runtime-loaded plugins put code on the hot path that the call graph reports as unreachable.

→ Treat a clean reachability report as evidence about static paths only and verify dynamic ones by inspection.

Stated by [Dependency Risk](../Dependency Risk.md).
