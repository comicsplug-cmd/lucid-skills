---
name: backend
lucid: domain
description: |
  HTTP service contracts: resources, status codes, pagination, filtering, caching, idempotency, concurrency control, rate limiting, resilience, async delivery, file transfer, versioning, errors, observability. Use when designing or reviewing an endpoint or the behaviour behind it. Not for: schema and query tuning, client-side data fetching, or system-wide boundaries.
agent_created: true
---

# Backend

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (14)

| Component | Principles | Knowledge |
|---|---|---|
| [Async Delivery](Async Delivery/Async Delivery.md) | 4 | 2 |
| [Concurrency Control](Concurrency Control/Concurrency Control.md) | 4 | 2 |
| [Errors](Errors/Errors.md) | 4 | 3 |
| [File Transfers](File Transfers/File Transfers.md) | 4 | 2 |
| [Filtering](Filtering/Filtering.md) | 4 | 3 |
| [HTTP Caching](HTTP Caching/HTTP Caching.md) | 4 | 3 |
| [Idempotency](Idempotency/Idempotency.md) | 4 | 5 |
| [Observability](Observability/Observability.md) | 4 | 2 |
| [Pagination](Pagination/Pagination.md) | 4 | 4 |
| [Rate Limiting](Rate Limiting/Rate Limiting.md) | 4 | 2 |
| [Resilience](Resilience/Resilience.md) | 4 | 2 |
| [Resources](Resources/Resources.md) | 4 | 4 |
| [Status Codes](Status Codes/Status Codes.md) | 4 | 3 |
| [Versioning](Versioning/Versioning.md) | 4 | 4 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs how the principles below are used: consult it at judgement points above the floors each component names.

Keep routing active: if the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router; there is no router skill.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a situation where the standard fails, and it names the
practitioner note that resolves it.
