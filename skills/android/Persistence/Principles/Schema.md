---
type: principle
---

# Schema

**A schema you cannot reconstruct is a migration you cannot test.**

The previous schema lives only in the exported JSON; without it the migration test has no database to open.

→ Commit the exported schema per version so the upgrade path is reproducible.

Stated by [Persistence](../Persistence.md).
