---
type: principle
---

# Client Secret

**A secret on the client is readable by every script on the origin.**

An injected dependency can read what your code stored in localStorage or IndexedDB, which is why session identifiers belong in HttpOnly cookies.

→ Keep secrets off the client and treat any client-stored value as public.

Stated by [Storage](../Storage.md).
