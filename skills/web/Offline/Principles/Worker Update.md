---
type: principle
---

# Worker Update

**A worker that updates without telling the page can strand an open tab.**

New HTML with old JS, or the reverse, fails in ways that look unrelated to the deploy.

→ Activate deliberately with a reload prompt rather than silent skipWaiting.

Stated by [Offline](../Offline.md).
