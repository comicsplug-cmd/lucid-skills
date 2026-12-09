---
type: principle
---

# Follows

**Enforcement follows the request path.**

A browser consent API sees only requests the browser makes; requests generated in a server container never pass through it.

→ Carry the consent state into the server container and enforce it there too.

Stated by [Consent](../Consent.md).
