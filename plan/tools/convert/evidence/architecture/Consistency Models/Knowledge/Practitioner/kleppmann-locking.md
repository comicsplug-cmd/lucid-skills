---
type: knowledge
kind: practitioner
url: https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html
---

# Martin Kleppmann: How to do distributed locking

Fencing tokens carry their own sequence so stale holders can be rejected.

<https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html>

## Locator

> Making the lock safe with fencing The fix for this problem is actually pretty simple: you need to include a fencing token with every write request to the storage service.
> — Martin Kleppmann: How to do distributed locking

Cited by [Consistency Models](../../Consistency Models.md).
