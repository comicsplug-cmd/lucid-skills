---
id: backend-engineering
name: backend-engineering
display_name: Backend Engineering
description: "Service and API design. Use when defining or changing an HTTP, GraphQL, or gRPC contract, choosing status codes and error shapes, adding pagination or versioning, making a mutation idempotent, designing queue and retry semantics, setting timeouts and backpressure, or specifying the observability contract for a service. Language-agnostic: it decides the contract, not the syntax."
version: 0.1.0
family: engineering
platforms: [all]
depends_on: []
referenced_by: [database, devops, rust, web]
last_verified: 2026-12-03
agent_created: true
---

# Backend Engineering

## Purpose

Define service contracts that survive their first client: predictable resources, honest errors,
idempotent mutations, bounded work, and failures that are observable rather than mysterious.

## When to Activate

- Designing or changing an API: REST resources, GraphQL schema, gRPC service.
- Choosing status codes, error bodies, or pagination.
- Making a write safe to retry.
- Designing a queue, worker, or webhook delivery.
- Setting timeouts, retry policy, rate limits, or backpressure.
- Specifying logs, metrics, and traces for a new endpoint.
- Versioning or deprecating an interface.

## When NOT to Activate

- Schema, index, or query-plan work — that is `database-engineering`.
- Language idiom and implementation — that is the language skill.
- Containers, CI, rollout — that is `devops-engineering`.
- Threat modelling, authn/authz policy — that is `cybersecurity-engineering`.
- Client rendering and state — that is `web-engineering`.

## Scope

**Owns:** resource modelling · HTTP/GraphQL/gRPC semantics · error contract · pagination and
filtering · versioning and deprecation · idempotency · delivery semantics and queue design ·
resilience policy (timeouts, retries, circuit breaking, backpressure) · rate limiting · the
observability contract.

**Defers to:** `database-engineering` for schema, indexes, and transactions · `devops-engineering` for hosting, scaling, and
rollout · `cybersecurity-engineering` for authentication design, authorization policy, and threat models ·
`language-engineering`/`web-engineering`/`android-engineering` for implementation · `qa-testing-engineering` for test strategy and contract-test tooling.

## Areas of Expertise

- Resource and operation naming that a client can guess correctly.
- Status codes used honestly rather than as a thin wrapper over exceptions.
- Idempotency keys and the dedupe store that makes them real.
- Transactional outbox for "write the row and publish the event" without a distributed transaction.
- Timeout budgets that add up across hops instead of multiplying.
- Retry policy that does not turn a blip into an outage.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have deep material on disk; the rest is held in this file.

- **API design** — Resources, status codes, errors, pagination, versioning
- **GraphQL and gRPC** — Schema evolution, resolvers, streaming semantics
- **Authentication and authorization** — Per-request checks, policy models
- **Business logic** — Transaction boundaries, invariants, domain errors
- **Caching** — Key design, invalidation, personalization hazards
- **Queues and distributed systems** — Delivery semantics, outbox, ordering
- **Idempotency** — Keys, dedupe stores, retry safety
- **Observability** — Logs, metrics, traces, correlation ids
- **Server architecture** — Timeouts, backpressure, rate limits, bulkheads

## Required Workflows

1. **Model resources and operations before endpoints.** Nouns are resources; verbs are methods or
   explicit actions. If the URL needs a verb, either the resource is missing or the operation is
   genuinely an action — name it as one.
2. **Write the error contract.** One shape, machine-readable `code`, human `message`, and a
   correlation id. Detail: `references/api/api-contracts.md`.
3. **Make every creating mutation idempotent.** An `Idempotency-Key` header plus a dedupe store with
   the original response, or a natural unique constraint. A client that retries after a timeout must
   not create two orders.
4. **Bound every list.** Cursor pagination with a maximum page size, and an explicit default.
5. **Design the async path with delivery semantics stated.** At-least-once is the realistic default;
   that means consumers must be idempotent.
6. **Set a timeout at every hop and a retry policy only where it is safe.**
7. **Define observability before shipping**: what is logged, which metrics exist, what a trace spans,
   and what alert fires.
8. **Verify.** Contract tests, a load test for the stated limit, and one injected failure to prove the
   retry and timeout paths.

## Engineering Standards

1. **Never return `200` with an error in the body.** The status code is the contract; a client's
   generic error handling depends on it.
2. **Status codes mean what they say.** `400` malformed, `401` unauthenticated, `403` unauthorized,
   `404` absent, `409` conflict, `422` semantically invalid, `429` rate limited, `5xx` our fault.
3. **Retries only for idempotent operations**, with exponential backoff and jitter, and a cap. Retrying
   a non-idempotent write is data corruption.
4. **Timeouts decrease down the stack.** If the gateway allows 10s, the service cannot allow 15s.
5. **No unbounded result sets.** Any endpoint that can return everything is a future outage.
6. **Errors are machine-readable.** A stable `code` string per failure class; the message is for
   humans and may change.
7. **Correlation id on every response and in every log line.** Without it, a support ticket cannot be
   traced.
8. **Authorization is checked server-side on every request**, not inferred from a hidden field or a
   client-side check.
9. **Secrets never in URLs or query strings.** They land in access logs and browser history.
10. **Breaking changes require a version or a migration window.** Silent field removal breaks clients
    you cannot see.

## Limitations

- Cannot judge implementation quality; that is the language skill and `code-review`.
- Cannot size infrastructure or estimate capacity cost — that is `devops-engineering`.
- Contract tests prove the contract is honored, not that the design is good.
- Cannot verify third-party webhook behavior; only the documented contract is knowable.
- Distributed-systems guarantees (exactly-once delivery, global ordering) are not achievable in the
  general case; this skill designs around that rather than pretending otherwise.

## Reference Index

See `references/index.md` for the per-subdomain map.

| File | Use when | ~Tokens |
|---|---|---|
| `references/api/api-contracts.md` | Designing or reviewing an endpoint | 800 |
| `references/reliability/reliability-and-delivery.md` | Writes, async work, or failure handling | 850 |

## Verification of Current Info

Last checked: 2026-12-03. HTTP semantics follow RFC 9110; this file restates the parts that matter for
API design and does not claim to be a substitute for the specification. GraphQL and gRPC behavior is
described at the level of contract, not version-specific syntax.

**Staleness rule.** A skill more than **90 days** past this date must be re-verified online before it is used: fetch the source, diff it, assess the impact, update this section and `metadata.yaml`, then re-run the tests. HTTP semantics follow RFC 9110; GraphQL and gRPC behavior is described at the level of contract, not version-specific syntax.

## Interaction with Other Skills

- **database:** supplies schema, indexes, and transaction behavior; this skill owns the API contract
  above it.
- **devops:** supplies deployment, scaling, and alerting plumbing.
- **cybersecurity:** supplies the threat model and auth policy; this skill enforces it per request.
- **rust / web / android:** implement the contract; they do not redefine it.
- **testing-qa:** supplies contract-test and load-test strategy.

## Precedence

Default: **third**, below user instruction and procedure engineering, above design and quality skills. Where a client convenience would weaken the contract, the contract wins.

