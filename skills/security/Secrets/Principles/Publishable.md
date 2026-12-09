---
type: principle
---

# Publishable

**A publishable key is not a secret.**

Treating identifiers as secrets adds awkward architecture without reducing exposure.

→ Separate the secret from the identifier and make rotation routine, with short-lived tokens where the platform supports them.

Stated by [Secrets](../Secrets.md).
