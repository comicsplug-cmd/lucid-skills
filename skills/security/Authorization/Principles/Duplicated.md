---
type: principle
---

# Duplicated

**Duplicated checks drift silently.**

Five copies of an admin test will disagree after the third policy change.

→ Centralize the decision in one policy function or engine called by every route.

Stated by [Authorization](../Authorization.md).
