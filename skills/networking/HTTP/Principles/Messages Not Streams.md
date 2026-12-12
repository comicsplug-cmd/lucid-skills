---
type: principle
---

# Messages Not Streams

**Clients and servers exchange individual messages, as opposed to a stream of data.**

HTTP's unit is the message — request and response — not the byte stream; corruption shows at message boundaries first.

→ Debug at message boundaries: request line, headers, body, response status.

Stated by [HTTP](../HTTP.md).
Sourced from [MDN: Overview of HTTP](../Knowledge/Standards/mdn-http-overview.md).
