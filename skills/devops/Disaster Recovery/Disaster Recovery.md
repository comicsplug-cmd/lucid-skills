---
type: component
domain: devops
---

# Disaster Recovery

## Principles (5)

- [Failover Half](Principles/Failover Half.md)
- [Path Recovery](Principles/Path Recovery.md)
- [Replication](Principles/Replication.md)
- [Targets](Principles/Targets.md)
- [Unmeasured](Principles/Unmeasured.md)

## Knowledge

### Standards

- [Kubernetes documentation](Knowledge/Standards/k8s-docs.md)

### Practitioner

- [Site Reliability Engineering (Google)](Knowledge/Practitioner/sre-book.md)

## Where this bends

The failure is a logical corruption — replicas carry it, and only a backup older than the corruption helps.

→ [Site Reliability Engineering (Google)](Knowledge/Practitioner/sre-book.md)
