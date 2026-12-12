---
name: networking
lucid: domain
description: |
  Networking fundamentals under the HTTP layer: DNS and addressing, TCP connections and the TLS handshake, HTTP on the wire, latency and round trips, proxies and content delivery networks, load balancing, and diagnosing network failures. Use when a problem lives below the application protocol, or before blaming the server. Not for: HTTP caching and status-code contracts (backend), or browser rendering performance (web).
agent_created: true
---

# Networking

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (7)

| Component | Principles | Knowledge |
|---|---|---|
| [DNS](DNS/DNS.md) | 3 | 2 |
| [Connections](Connections/Connections.md) | 3 | 2 |
| [HTTP](HTTP/HTTP.md) | 3 | 2 |
| [Latency](Latency/Latency.md) | 3 | 2 |
| [Proxies and CDNs](Proxies and CDNs/Proxies and CDNs.md) | 3 | 2 |
| [Load Balancing](Load Balancing/Load Balancing.md) | 3 | 2 |
| [Diagnosis](Diagnosis/Diagnosis.md) | 3 | 2 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs choices left open: name the default, refuse it and its well-known opposite, and move toward a fact of this case. Where the standard transport behaviour is correct, it passes silently.

Keep routing active: if you have not routed yet this session, summon the CLI with the `lucid-cli` skill. When the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a category of situation where the standard fails, and it names the
practitioner note that resolves it.
