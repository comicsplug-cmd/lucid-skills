---
type: principle
---

# Signed

**A signed token with no server state cannot be ended.**

Its validity is a mathematical fact until expiry, so logging out everywhere has nothing to update.

→ Decide revocation before issuing the token and keep a record or token version to update.

Stated by [Sessions](../Sessions.md).
