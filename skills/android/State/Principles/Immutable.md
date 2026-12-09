---
type: principle
---

# Immutable

**Immutable state makes a frame a single coherent value.**

A val data class replaced wholesale gives every frame one snapshot; state shared by reference makes the result depend on mutation order.

→ Replace the state object on change rather than mutating it in place.

Stated by [State](../State.md).
