---
type: principle
---

# Separate

**Separate flows produce half-updated frames.**

Several StateFlows let a screen observe one change before the other, showing content from one and error from another.

→ Expose one StateFlow<UiState> with a sealed state, so impossible combinations cannot be represented.

Stated by [State](../State.md).
