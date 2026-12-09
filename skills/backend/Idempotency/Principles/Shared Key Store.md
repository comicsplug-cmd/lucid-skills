---
type: principle
---

# Shared Key Store

**The key store is shared or the guarantee is not one.**

A key in process memory is invisible to the instance that receives the retry.

→ Put keys in storage all instances reach and make the write atomic.

Stated by [Idempotency](../Idempotency.md).
