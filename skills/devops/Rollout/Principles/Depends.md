---
type: principle
---

# Depends

**Reversibility depends on the state the code wrote.**

A canary cannot unwrite a new schema shape even after reverting the artifact.

→ Expand the schema and deploy code separately so each step can be undone.

Stated by [Rollout](../Rollout.md).
