---
type: principle
---

# Bypass

**Bytes should not pass through the process that authorises them.**

Proxying a large upload consumes a connection and the application's memory for work that storage does better.

→ Issue a scoped URL and let the client transfer directly to storage.

Stated by [File Transfers](../File Transfers.md).
