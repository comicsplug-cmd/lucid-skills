---
type: component
domain: backend
---

# Resilience

## Principles (4)

- [Backoff](Principles/Backoff.md)
- [Deadline](Principles/Deadline.md)
- [Retry Multiplication](Principles/Retry Multiplication.md)
- [Synchronised Wave](Principles/Synchronised Wave.md)

## Knowledge

### Standards

- [HTTP Semantics](Knowledge/Standards/rfc9110.md)

### Practitioner

- [Timeouts, retries, and backoff with jitter](Knowledge/Practitioner/aws-retries.md)

## Where this bends

The dependency is down for an hour — backoff still amplifies, and only the breaker helps.

→ [Timeouts, retries, and backoff with jitter](Knowledge/Practitioner/aws-retries.md)
