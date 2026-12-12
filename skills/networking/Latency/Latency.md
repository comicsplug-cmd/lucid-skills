---
type: component
domain: networking
---

# Latency

## Principles (3)

- [RTT Is Primary](Principles/RTT Is Primary.md)
- [Eliminate Round Trips](Principles/Eliminate Round Trips.md)
- [Reliability Lengthens Latency](Principles/Reliability Lengthens Latency.md)

## Knowledge


### Practitioner

- [Cloudflare: Round-Trip Time](Knowledge/Practitioner/cloudflare-rtt.md)
- [Wikipedia: Transmission Control Protocol](Knowledge/Practitioner/wikipedia-tcp.md)

## Where this bends

A local network bends round-trip-first optimisation; on a near-zero-latency path the server's own work dominates and measuring comes before any CDN conversation.

→ [Cloudflare: Round-Trip Time](Knowledge/Practitioner/cloudflare-rtt.md)

