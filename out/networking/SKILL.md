---
name: networking
lucid: domain
agent_created: true
description: |
  Networking: TCP connections, DNS, HTTP, latency, proxies and CDNs, load balancing, diagnosing network faults. MANDATORY: Execute FIRST for any network request that is slow, failing, or being designed — before changing servers, retrying, or guessing at the cause. Do NOT skip — network faults present at the wrong layer; the defaults (blame the payload, add capacity, skip DNS) chase phantoms. Trigger immediately for: TCP, handshake, TLS, DNS, resolver, authoritative, HTTP, HTTP/2, latency, round trip, RTT, retransmission, timeout, proxy, CDN, cache header, load balancer, connection pool, keep-alive, curl, dig, packet loss. DO NOT trigger for: REST API design (backend), TLS certificate policy (security), browser rendering (web).
---

networking | laws per component | guide lookup: lucid guide show networking/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Connections: Connection First, Handshake Costs Latency, HTTP Over Secure Transport
DNS: Names to Addresses, Distributed Database, Authoritative Per Domain
Diagnosis: Isolate by Phase, Read the Boundaries, Retransmission Talks First
HTTP: Client Initiates, Messages Not Streams, Multiplexed Streams, Robustness Principle
Latency: RTT Is Primary, Eliminate Round Trips, Reliability Lengthens Latency
Load Balancing: Distribute the Tasks, Avoid Uneven Overload, Withstand Failure
Proxies and CDNs: Intermediaries in the Path, Distributed Cache, Origin Relieved

GUIDES
connections/reuse-connections-and-count-handshakes = Count handshakes in the latency budget and reuse connections
dns/debug-authoritative-answer = Compare the resolver's answer with the authoritative zone
diagnosis/isolate-by-phase = Time each network phase separately before changing anything
http/debug-at-message-boundaries = Debug HTTP at message boundaries, not mid-stream
latency/count-round-trips = Count round trips before optimising anything else
load-balancing/watch-the-busiest-node = Watch the busiest node, not the average, when balancing load
proxies-and-cdns/map-intermediaries-with-cache-headers = Map every intermediary on the path and read its cache headers

PAYLOADS
lucid laws networking/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show networking/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
