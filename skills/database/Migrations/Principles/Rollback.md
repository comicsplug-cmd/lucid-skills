---
type: principle
---

# Rollback

**A rollback that drops data is a second incident.**

The column now holds writes the old code never saw, so reversing the schema discards them.

→ Write the reverse as a separate, data-preserving migration.

Stated by [Migrations](../Migrations.md).
