---
type: principle
---

# Stateful

**For a stateful resource, replacement is data loss with a confirmation prompt.**

The plan reads like a version bump while the provider tears down the database.

→ Import existing resources and treat every replacement of state as an outage.

Stated by [Iac](../Iac.md).
