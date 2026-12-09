---
type: principle
---

# Client

**A client instance owns the connection pool.**

Constructing one per call re-negotiates TLS and leaks sockets under load, so the failure appears as exhaustion rather than a slow request.

→ Hold one configured client for the app and change it in one place.

Stated by [Networking](../Networking.md).
