---
type: principle
---

# HTTP Over Secure Transport

**HTTP is sent over TCP or over a TLS-encrypted TCP connection.**

The transport stack under HTTP is TCP, optionally wrapped in TLS; failures in either layer present identically at the HTTP layer.

→ Budget the TLS handshake beside the TCP handshake; both complete before the first request byte.

Stated by [Connections](../Connections.md).
Sourced from [MDN: Overview of HTTP](../Knowledge/Standards/mdn-http-overview.md).
