---
type: principle
---

# Failure Boundary

**A boundary contains a failure; it cannot repair the content.**

An error boundary swaps a crashed region for a fallback, but a successful response with a malformed shape renders a broken region that no boundary recognises as failed.

→ Treat validation as the fallback for data failures.

Stated by [Client Resilience](../Client Resilience.md).
