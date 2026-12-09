---
type: principle
---

# Saved

**Saved state is a small parcel, not a cache.**

It travels through a binder transaction with a roughly 1MB limit, so a list or bitmap fails exactly when the app is being restored.

→ Save identifiers and scroll positions and re-fetch the data.

Stated by [Lifecycle](../Lifecycle.md).
