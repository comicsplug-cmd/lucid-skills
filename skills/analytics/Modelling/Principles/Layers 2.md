---
type: principle
---

# Layers 2

**Layers exist to keep a change local.**

Staging models mirror sources, intermediate models join, and marts serve a business domain; a mart joined to staging bypasses the seam and propagates every source change.

→ Keep the layers and put business logic in models rather than in the query.

Stated by [Modelling](../Modelling.md).
