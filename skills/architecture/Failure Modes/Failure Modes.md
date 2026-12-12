---
type: component
domain: architecture
---

# Failure Modes

## Principles (6)

- [Abort Condition](Principles/Abort Condition.md)
- [Degradation](Principles/Degradation.md)
- [Late Breaker](Principles/Late Breaker.md)
- [Shared Pool](Principles/Shared Pool.md)
- [Slow Failure](Principles/Slow Failure.md)

- [Distributed Fallacies](Principles/Distributed Fallacies.md)

## Knowledge

### Standards

- [AWS Well-Architected Framework](Knowledge/Standards/aws-wa.md)

### Practitioner

- [Principles of Chaos Engineering](Knowledge/Practitioner/chaos.md)

- [Wikipedia: Fallacies of Distributed Computing](Knowledge/Practitioner/wikipedia-fallacies-distributed.md)

## Where this bends

The dependency fails slowly — every timeout fires at once and the retry storm is the outage.

→ [Principles of Chaos Engineering](Knowledge/Practitioner/chaos.md)
