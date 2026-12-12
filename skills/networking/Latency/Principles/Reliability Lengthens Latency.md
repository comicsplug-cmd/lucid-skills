---
type: principle
---

# Reliability Lengthens Latency

**Retransmission and error detection add reliability but lengthen latency.**

Under loss, reliability mechanisms spend time resending; latency spikes are often retransmission waiting, not server slowness.

→ Measure loss first when latency spikes; retransmission is the symptom talking.

Stated by [Latency](../Latency.md).
Sourced from [Wikipedia: Transmission Control Protocol](../Knowledge/Practitioner/wikipedia-tcp.md).
