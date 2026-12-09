---
id: contracts
component: contracts
domain: architecture
summary: Publish what the consumer depends on, and let their tests prove the provider still meets it.
load_when: Two components talk, and one of them is about to change — "changing one thing breaks the other".
bends_when: the consumer's test runs against a mock — it proves the mock, and the provider still breaks
sources: [iso42010, aws-wa, fowler-bliki]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A schema describes presence, not permission.** It can tell you a field exists but not that a consumer may rely on it being absent sometimes. → Write the contract from the consumer's expectations, including errors and guarantees.

**A test against a mock proves the mock.** Passing consumer expectations against a stub says nothing about the provider that will serve production. → Verify registered expectations against the provider in CI, where the fix is cheap.

**Compatibility is a property of the change, not of the release note.** Adding an optional field and narrowing a type have opposite effects on consumers, so both cannot be called a v2. → Classify the change before making it and deprecate with a date and a signal.

**Unstated failure behaviour gets invented by every caller.** If the contract omits timeouts and retry policy, each consumer guesses differently and the guesses multiply load on a failing provider. → Put timeout, retry and overload behaviour in the contract itself.

**A tolerant reader turns additive changes into non-events.** Ignoring unknown fields removes the need to coordinate on every new field a provider adds. → Make consumers tolerant and enforce compatibility rules at publish time.

## What good looks like

Each boundary has a contract written from the consumer's side, and a change to it is a versioned event
rather than a production surprise.

## How to

1. Write the contract as the consumer experiences it: inputs, outputs, errors, and the guarantees —
   ordering, latency, idempotency, and what a retry does.
2. Test it from the consumer. Consumer-driven contract tests run the consumer's expectations against the
   provider in CI. A schema tells you a field exists; only the consumer's test tells you whether it may be
   absent.
3. Classify the change before making it. Adding an optional field is compatible; removing a field,
   narrowing a type, or tightening a constraint is not. Deprecate with a date and a signal rather than a
   release note nobody reads.
4. State the failure behaviour in the contract: timeout value, retry policy, and what the provider does
   when overloaded. Callers invent this if you leave it out, differently each time.
5. One contract per consumer group, not per consumer. Two groups with genuinely different needs are two
   contracts, and that is a decision worth naming.

## Worked example

```yaml
# contract: orders-api v2, consumer: checkout
get_order:
  input:  {id: uuid}
  output: {id, status, total_cents, currency}
  guarantees:
    latency_p99: 200ms
    idempotent: true
    status: one of [open, paid, cancelled]
  errors:
    404: order not found — do not retry
    503: retry with backoff, max 3
```

The `errors` block is the part consumers actually depend on, and the part usually missing from the
document.

## Variations

- **Schema registry** for event contracts, with compatibility rules enforced at publish time — the broker
  rejects an incompatible schema rather than a consumer discovering it.
- **Contract tests in the provider's CI**, running every registered consumer's expectations. Breaks the
  provider build, which is where the fix is cheap.
- **Tolerant reader** on the consumer side: ignore unknown fields, so additive changes never need
  coordination.

## Where this bends

Assumes the consumer's test exercises the provider. A test against a mock proves the mock, and the provider still breaks on release. `fowler-bliki`

## Signals you got it wrong

- A provider change that breaks a consumer, found by a customer.
- A contract document older than the code it describes.
- Consumers parsing a field that the provider considers internal.
- Every consumer with its own retry policy, none of them matching the provider's capacity.
