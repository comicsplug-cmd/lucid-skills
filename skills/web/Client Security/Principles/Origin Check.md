---
type: principle
---

# Origin Check

**A message listener accepts any origin until told otherwise.**

postMessage carries no proof of sender, so a framed page can send commands that look local.

→ Check event.origin on every listener.

Stated by [Client Security](../Client Security.md).
