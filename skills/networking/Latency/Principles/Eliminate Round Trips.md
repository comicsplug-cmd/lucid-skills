---
type: principle
---

# Eliminate Round Trips

**Latency improves by reducing round-trip time and eliminating required round trips.**

Each required round trip is latency paid in full before work begins; protocols that chatter pay it repeatedly.

→ Count round trips in every protocol exchange and remove the ones that carry no information.

Stated by [Latency](../Latency.md).
Sourced from [Cloudflare: Round-Trip Time](../Knowledge/Practitioner/cloudflare-rtt.md).
