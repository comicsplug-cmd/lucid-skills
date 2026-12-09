---
type: principle
---

# Foreign Key

**A missing foreign key becomes a cleanup job.**

The database accepts the orphan now and a script has to find it later.

→ Declare the relation with an explicit delete action at design time.

Stated by [Schema Design](../Schema Design.md).
