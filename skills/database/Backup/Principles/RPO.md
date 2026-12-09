---
type: principle
---

# RPO

**RPO defines the shape of the backup, not the reverse.**

A nightly dump can only ever return yesterday, so a business that accepts five minutes of loss needs continuous WAL.

→ Write the two objectives before choosing the mechanism.

Stated by [Backup](../Backup.md).
