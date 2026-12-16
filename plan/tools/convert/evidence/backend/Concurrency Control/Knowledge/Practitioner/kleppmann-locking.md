---
type: knowledge
kind: practitioner
url: https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html
---

# Martin Kleppmann: How to do distributed locking

Fencing tokens make writes from stale lock holders rejectable.

<https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html>

## Locator

> you need to include a fencing token with every write request to the storage service.
> — How to do distributed locking: Making the lock safe with fencing

Cited by [Concurrency Control](../../Concurrency Control.md).
