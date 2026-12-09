---
type: principle
---

# Attachment

**Hydration attaches to markup; it does not recreate it.**

When the client's first tree differs, the framework discards the server DOM and rebuilds it, producing the flicker and focus loss the user noticed.

→ Make the first client render a pure function of the same data the server had.

Stated by [Hydration](../Hydration.md).
