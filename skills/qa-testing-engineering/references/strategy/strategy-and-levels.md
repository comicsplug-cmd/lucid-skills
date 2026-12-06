# Strategy and Levels

## Risk first

Rank candidate areas by **cost of failure**, not by how easy they are to cover:

| Area | Why it ranks high |
|---|---|
| Authorization decisions | A bug is a data breach; positive and negative cases both needed |
| Money, quantity, units | Arithmetic errors are silent and compounding |
| Parsers at a trust boundary | Where malformed input becomes a vulnerability |
| Migrations and rollback | Failure is destructive and often unrecoverable |
| Irreversible actions | Delete, publish, send, charge |
| Idempotency | Retries happen; duplicates are user-visible |

Everything else is optional, and saying so is the point of a strategy.

## Choosing the level

| Level | Catches | Cost | Use for |
|---|---|---|---|
| **Unit** | Logic errors in one function | Milliseconds | Pure logic, calculations, policies, parsers |
| **Integration** | Wiring, serialization, queries | Tens of ms–seconds | Repository against a real database, handler against a router |
| **Contract** | Provider/consumer mismatch | Fast | Every service boundary |
| **End-to-end** | Whole-flow breakage | Seconds–minutes, flaky | A handful of critical journeys |
| **Manual / exploratory** | What nobody imagined | Human time | New features, before a release |

The question is not "which is best" but "what is the cheapest level that would have caught this bug".

### The pyramid, honestly

The classic shape — many unit, some integration, few e2e — is right for logic-heavy systems. UI-heavy
products often do better with a "trophy": fewer pure units, more integration tests at the component
level, because the value is in the composition.

What is always wrong: **an ice-cream cone** — mostly end-to-end, few units. Slow, flaky, and it tells
you *that* something broke without telling you *where*.

### The inverted-pyramid trap

End-to-end tests feel like real confidence. They are also slow, flaky, and diagnose poorly. Ten e2e tests
that each take 40 seconds cost seven minutes of every pipeline run and produce most of its flakes.

## Test data

| Approach | Use | Problem |
|---|---|---|
| Inline literals | One-off, small values | Duplication; the value's meaning is unclear |
| Builder per test | Default for entities | Slight verbosity |
| Shared fixture | Never, at scale | Hidden coupling; changing one field breaks forty tests |
| Factory with sequence | Bulk generation | Non-deterministic ids leak into assertions |
| Seeded snapshot | Golden-file tests | The snapshot becomes the specification, including its bugs |

Rules:

- **A builder with sensible defaults plus explicit overrides.** The test states only what it cares about.
- **Unique, non-guessable ids** in tests to catch code that assumes a specific id.
- **Never share mutable state between tests.** Parallel execution exposes this immediately, which is a
  feature.
- **Time is injected.** A test that calls the system clock is a test that fails on the last day of a
  month.

## Contract testing

Where two services meet, a contract test is cheaper and faster than a full integration environment.

- The consumer declares what it needs from the provider.
- The provider verifies it still satisfies every consumer's declaration.
- A breaking change fails in the provider's pipeline, before deployment, with the consumer's name in the
  error.

This replaces "we found it in staging" with "we found it in review".

## Performance testing

- Model the load on **real traffic distribution**, not on a uniform random spread. The tail is the point.
- Measure p95 and p99, never the mean. A mean hides the users who leave.
- Establish a baseline before optimizing, and compare against it.
- Test the failure path: what happens at 2× expected load, and does it degrade or collapse?
- A load test with no assertion about acceptable latency is a graph, not a test.

## Migration tests

For every schema change:

1. Apply forward on a copy with realistic volume.
2. Apply the rollback on that copy.
3. Apply forward again if the migration claims idempotency.
4. Assert data integrity after each step — row counts, constraint satisfaction, a checksum on a sample.
5. Record the duration. A four-minute migration changes the deployment plan.
