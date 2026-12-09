---
type: principle
---

# Deadline

**A request without a timeout is a spinner without an end.**

The UI cannot distinguish slow from gone if the promise never settles.

→ Bound every request with a timeout and degrade in a stated order.

Stated by [Client Resilience](../Client Resilience.md).

## Also stated in

- Backend — Resilience
