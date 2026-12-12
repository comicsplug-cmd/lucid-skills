---
type: principle
priority: consult
---

# Default

**The average network problem is diagnosed by restarting things until the symptom moves.**

The first network failure that comes to mind is treated the same as every other: restart the service, redeploy, wait. Name that default in one line before touching anything. Then name its well-known opposite — packet captures and protocol archaeology for a problem a single DNS lookup would have answered — and refuse both unless the case truly asks for one. The opposite is a default too: it could belong to any outage, and it fails the same way. Move instead to a third answer from a fact of this case: which phase fails — resolve, connect, handshake, request — and what the measurements at that boundary say. In this domain the loop is a `consult`: it binds where a choice is genuinely open, and where the transport is behaving normally it passes silently. A failure isolated to one phase by evidence is the goal; a failure fixed by ritual restart is the default wearing new clothes. Before showing the work, ask: could this be the answer to a different outage? Is this restarting again? Can I say why it fits here in one sentence? If the third answer is no, move it.

## The default here

| Component | The default | The floor |
|---|---|---|
| [DNS](DNS/DNS.md) | Blaming the server before the name resolves | Resolve first; authority per domain
| [Connections](Connections/Connections.md) | Assuming a connection exists because the code calls it | Handshake counted and verified before first byte
| [HTTP](HTTP/HTTP.md) | Debugging payloads in a transport failure | Messages at boundaries; streams over one connection
| [Latency](Latency/Latency.md) | Optimising server code against round-trip costs | Round trips counted and eliminated
| [Proxies and CDNs](Proxies and CDNs/Proxies and CDNs.md) | Origin assumed to face every user directly | Geographically distributed cache close to users
| [Load Balancing](Load Balancing/Load Balancing.md) | One node absorbing everything until it falls | Tasks distributed; busiest node watched
| [Diagnosis](Diagnosis/Diagnosis.md) | Restart until the symptom moves | Failures isolated by phase with measurements

→ Follow this principle first in every component of this domain: name the default in one line, refuse it and its well-known opposite, and move toward a fact of this case, with a one-sentence reason for every consequential choice.

Stated by [Networking](SKILL.md).
