---
type: principle
---

# Eviction

**Client storage is evictable.**

The browser clears it under pressure and Safari clears after seven days of inactivity, so anything the user would miss needs a request for persistence and a server copy.

→ Call persist() for important data and surface when it was not granted.

Stated by [Storage](../Storage.md).
