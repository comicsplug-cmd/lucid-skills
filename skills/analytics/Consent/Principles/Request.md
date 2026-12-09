---
type: principle
---

# Request

**The request is the collection, not the event.**

Loading a tag manager and suppressing events still sends IP and user agent to a vendor, so the observable act happens before the dashboard sees anything.

→ Gate the tag before it loads rather than filtering events after it runs.

Stated by [Consent](../Consent.md).
