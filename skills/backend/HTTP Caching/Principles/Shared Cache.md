---
type: principle
---

# Shared Cache

**A shared cache assumes the answer is the same for everyone.**

It stores one representation under one key and hands it to the next caller.

→ Mark anything derived from the caller private before it reaches a shared cache.

Stated by [HTTP Caching](../HTTP Caching.md).
