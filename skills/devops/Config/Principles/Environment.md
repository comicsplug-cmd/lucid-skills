---
type: principle
---

# Environment

**A secret in the environment turns the process table and logs into leak paths.**

Environment values are readable by more of the system than a scoped secret store.

→ Keep secrets in a secret manager and give them different lifetimes from ordinary config.

Stated by [Config](../Config.md).
