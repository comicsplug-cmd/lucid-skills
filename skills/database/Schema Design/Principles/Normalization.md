---
type: principle
---

# Normalization

**Each fact is stored once; redundancy is where anomalies breed.**

Most 3NF relations are free of insertion, updation, and deletion anomalies, because a fact stored in one place has one place to change. Copies of the same fact are updated in one place and stale in every other, and the disagreement is discovered by readers, not writers.

→ Decompose tables until each fact lives in one place keyed by its subject; denormalize only as a measured, documented exception.

Stated by [Schema Design](../Schema Design.md).
Sourced from [Wikipedia: Database Normalization](../Knowledge/Practitioner/wikipedia-database-normalization.md).
