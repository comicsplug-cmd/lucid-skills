---
type: principle
---

# Read the Boundaries

**Diagnosis reads the messages at each boundary a request crosses.**

Clients and servers exchange individual messages; each intermediary that terminates HTTP rewrites the message it forwards.

→ Capture the request and response as received and as sent at every boundary on the path.

Stated by [Diagnosis](../Diagnosis.md).
Sourced from [MDN: Overview of HTTP](../Knowledge/Standards/mdn-http-overview.md).
