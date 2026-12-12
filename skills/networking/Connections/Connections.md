---
type: component
domain: networking
---

# Connections

## Principles (3)

- [Connection First](Principles/Connection First.md)
- [Handshake Costs Latency](Principles/Handshake Costs Latency.md)
- [HTTP Over Secure Transport](Principles/HTTP Over Secure Transport.md)

## Knowledge


### Standards

- [MDN: Overview of HTTP](Knowledge/Standards/mdn-http-overview.md)

### Practitioner

- [Wikipedia: Transmission Control Protocol](Knowledge/Practitioner/wikipedia-tcp.md)

## Where this bends

Long-lived connections bend handshake-counting; the setup cost is paid once and amortised, which is exactly why connection reuse is a performance feature.

→ [Wikipedia: Transmission Control Protocol](Knowledge/Practitioner/wikipedia-tcp.md)

