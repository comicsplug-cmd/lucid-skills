---
type: component
domain: devops
---

# Rollout

## Principles (5)

- [Blast](Principles/Blast.md)
- [Depends](Principles/Depends.md)
- [Rollback Moved](Principles/Rollback Moved.md)
- [Rollout](Principles/Rollout.md)
- [Separating](Principles/Separating.md)

## Knowledge

### Standards

- [Kubernetes documentation](Knowledge/Standards/k8s-docs.md)

### Practitioner

- [Site Reliability Engineering (Google)](Knowledge/Practitioner/sre-book.md)


### Examples

- [Worked example: a rollout with an abort condition](Knowledge/Practitioner/example-worked-example-a-rollout-with-an-abort-condition.md)

## Where this bends

The change includes a schema migration — a canary cannot roll back once the new code has written the new shape.

→ [Site Reliability Engineering (Google)](Knowledge/Practitioner/sre-book.md)

## Support

Rollback depends on the state the code wrote. Expand the schema, deploy code
separately, and keep the previous image digest so rollback is a redeploy, not a
rebuild.
