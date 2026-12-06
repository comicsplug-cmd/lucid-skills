# The Anatomy of a Contract

## Four parts, and the fourth is the one people skip

| Part | Question it answers | Missing means |
|---|---|---|
| **Shape** | What is sent, in what types, in what order | Builders invent different shapes |
| **Guarantees** | What the provider promises, including errors | Consumers assume behaviour that is not promised |
| **Non-guarantees** | What consumers must not rely on | Internal change becomes a breaking change |
| **Owner** | Who decides when it changes | Two owners, or none, and it drifts |

A contract with shape only is a schema. It will break the first time the implementation changes.

## Worked example — HTTP

```markdown
### Contract: POST /invoices/{id}/match
Shape
  Request:  { "candidates": [ { "invoice_id": string, "amount_minor": int, "currency": "ISO-4217" } ] }
  Response 200: { "matched": [ { "invoice_id": string, "confidence": 0..1 } ] }
  Errors:   400 invalid payload · 404 unknown invoice · 409 already matched · 429 rate limited

Guarantees
  - Idempotent on (invoice_id, candidates) for 24h: repeating the call returns the same result.
  - Errors are JSON: { "code": string, "message": string }.
  - 429 includes Retry-After in seconds.
  - Response time p99 < 800ms at 50 rps.

Non-guarantees
  - Order of `matched` is not significant.
  - `confidence` is not comparable across releases.
  - New fields may be added; clients must ignore unknown fields.
  - No guarantee of matching across currencies.

Owner: backend-engineering
```

The non-guarantees are what let the provider change internals without a migration.

## Worked example — event

```markdown
### Contract: invoice.matched (v2)
Shape:   { "event_id", "occurred_at", "invoice_id", "matched_by", "confidence" }
Guarantees
  - At-least-once delivery; consumers must deduplicate on event_id.
  - Emitted after the database commit, never before.
  - v2 adds `confidence`; v1 consumers can ignore it.
Non-guarantees
  - Ordering across invoices; ordering within an invoice is best-effort.
  - Delivery latency; assume minutes, not milliseconds.
Owner: backend-engineering
```

"At-least-once" plus "deduplicate" is a contract, not a caveat. Stated as a caveat, every consumer
builds a different workaround.

## Worked example — module

```markdown
### Contract: Billing.charge(order) → ChargeResult
Shape:   charge(order: Order): ChargeResult { status, charge_id?, failure? }
Guarantees
  - Pure with respect to Order: does not mutate the caller's object.
  - Returns `failure` for declined cards; throws only for programmer error.
  - Retries are the caller's responsibility, with an idempotency key.
Non-guarantees
  - Which payment provider is used.
  - Whether a charge is synchronous with settlement.
Owner: language-engineering (implementation) / software-architecture (contract)
```

## Versioning

| Change | Breaking? | Action |
|---|---|---|
| Add an optional response field | No | Ship; consumers ignore unknown fields |
| Add a required request field | **Yes** | New version, or default it server-side |
| Remove or rename a field | **Yes** | Deprecate, dual-serve, then remove |
| Change a type (int → string) | **Yes** | New field, migrate, retire |
| Change error semantics | **Yes** | Version it; consumers branch on codes |

Rule: **additive changes are cheap; everything else is a migration.**

## Contract tests

A contract without a test is a wish.

| Test | Proves |
|---|---|
| Provider test against the contract file | The provider honours shape and errors |
| Consumer test against a stub generated from the contract | The consumer uses only guaranteed behaviour |
| Negative test: unknown field | Consumers ignore additions |
| Negative test: error payload | Consumers handle documented errors, not strings |

Run them in CI. A contract test that runs only locally is documentation.

## Arbitration

When two agents disagree about a contract:

1. The **owner** decides, and the owner is named in the contract, not inferred.
2. If no owner is named, `software-architecture` assigns one and records an ADR.
3. The losing side's constraint is recorded as a non-guarantee or a follow-up, not silently dropped.

An unowned contract is the most common cause of two incompatible implementations that both pass their
own tests.
