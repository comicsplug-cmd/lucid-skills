---
type: principle
---

# Bypass

**The process that authorises a transfer is the wrong place to carry its bytes.**

Proxying a large upload consumes a connection and the application's memory for work that storage does better.

→ Issue a scoped URL and let the client transfer directly to storage.

Stated by [File Transfers](../File Transfers.md).
