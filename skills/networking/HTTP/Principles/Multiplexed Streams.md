---
type: principle
---

# Multiplexed Streams

**HTTP/2 multiplexes multiple requests over a single TCP connection.**

Multiplexing fixes HTTP-transaction-level head-of-line blocking by interleaving streams on one connection; the blocking does not vanish, it moves to the transport.

→ Expect many streams on one connection under HTTP/2; diagnose stalls at stream and connection level both.

Stated by [HTTP](../HTTP.md).
Sourced from [Wikipedia: HTTP/2](../Knowledge/Practitioner/wikipedia-http2.md).
