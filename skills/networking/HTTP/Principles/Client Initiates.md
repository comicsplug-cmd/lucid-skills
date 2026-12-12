---
type: principle
---

# Client Initiates

**HTTP is a client-server protocol: requests are initiated by the recipient.**

Servers answer; clients ask. Tracing a failure from the wrong end reads responses for a request nobody sent.

→ Trace every HTTP failure from the initiating request outward.

Stated by [HTTP](../HTTP.md).
Sourced from [MDN: Overview of HTTP](../Knowledge/Standards/mdn-http-overview.md).
