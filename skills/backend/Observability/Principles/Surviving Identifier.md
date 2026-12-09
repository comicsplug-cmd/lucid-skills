---
type: principle
---

# Surviving Identifier

**A request is only traceable if its identifier survives every hop.**

The edge that generated the id cannot see downstream work unless each service forwards it.

→ Propagate traceparent on every outbound call and return the id to the client.

Stated by [Observability](../Observability.md).
