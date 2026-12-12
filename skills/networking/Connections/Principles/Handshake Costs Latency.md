---
type: principle
---

# Handshake Costs Latency

**The three-way handshake adds reliability and lengthens latency.**

Reliability is bought with round trips; every new connection pays the handshake before the first byte of application data.

→ Count TCP and TLS handshakes in every connection budget; reuse connections to amortise them.

Stated by [Connections](../Connections.md).
Sourced from [Wikipedia: Transmission Control Protocol](../Knowledge/Practitioner/wikipedia-tcp.md).
