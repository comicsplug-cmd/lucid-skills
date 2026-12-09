---
type: principle
---

# Identifier

**A session identifier is a bearer credential.**

Whoever holds it is the user, so a predictable value or one derived from a user id is a forged identity.

→ Generate at least 128 bits from a CSPRNG and store only a hash.

Stated by [Sessions](../Sessions.md).
