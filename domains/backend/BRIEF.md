---
name: backend
scope: HTTP APIs, data contracts, and what the service does on failure.
description: |
  How-to guidance for HTTP, GraphQL and gRPC service contracts: resource naming,
  status codes, RFC 9457 error bodies, pagination, idempotency, versioning and
  deprecation, timeouts and retries, queues and transactional outbox, and
  OpenTelemetry observability. Use when designing or reviewing an API, an
  endpoint, an error shape, a retry policy, or a message queue.
---

# Backend Engineering

Nine guides. Search first, then read the one that matches.

```sh
lucid search "idempotent create" --domain backend
lucid retrieve backend/idempotency
```

`lucid list backend` shows the inventory with measured token counts. Each guide is 400-700 tokens;
retrieve a single section (`backend/idempotency#conflicts`) when that is all the question needs.

If nothing matches, the topic is not covered here — say so rather than inventing a pattern, and search
the neighbouring domain before concluding.
