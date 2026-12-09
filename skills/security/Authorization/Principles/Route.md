---
type: principle
---

# Route

**A route is not an object.**

A role check on the invoice endpoint lets any member read any invoice, because the id was never part of the decision.

→ Include the object in the check and verify the caller's relationship to it.

Stated by [Authorization](../Authorization.md).
