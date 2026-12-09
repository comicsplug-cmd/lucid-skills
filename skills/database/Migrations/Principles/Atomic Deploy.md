---
type: principle
---

# Atomic Deploy

**A deploy is not atomic across instances.**

Old and new code run against the same database at once, so a schema change that breaks either one is an outage.

→ Split the change into expand, migrate, switch and contract deploys.

Stated by [Migrations](../Migrations.md).
