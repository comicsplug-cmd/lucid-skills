---
type: principle
---

# Connection First

**TCP is connection-oriented: sender and receiver establish a connection before data flows.**

Connection establishment is a separate, fallible step with agreed parameters; payload debugging before it succeeds argues with a phantom.

→ Verify the connection is established before sending or blaming any payload.

Stated by [Connections](../Connections.md).
Sourced from [Wikipedia: Transmission Control Protocol](../Knowledge/Practitioner/wikipedia-tcp.md).
