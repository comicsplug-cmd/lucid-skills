---
type: principle
---

# User

**A request the user is waiting on needs a scope that survives the screen.**

A coroutine in a ViewModel dies with the screen, while a network constraint keeps deferrable work alive across process death.

→ Choose the owner from the work's lifetime and surface connectivity as a state the UI can render.

Stated by [Networking](../Networking.md).
