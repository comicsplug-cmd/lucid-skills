---
type: principle
---

# Shrinking

**Shrinking only removes what the compiler can see.**

R8 cannot delete code reached reflectively, so a blanket -keep preserves dead paths along with the live one.

→ Keep keep-rules narrow and treat a broad rule as a question about reflection.

Stated by [App Size](../App Size.md).
