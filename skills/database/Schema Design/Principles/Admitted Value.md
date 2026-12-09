---
type: principle
---

# Admitted Value

**A type that admits the wrong value is a bug deferred.**

float accepts a price and timestamp accepts a moment with no zone, so the error appears in a report months later.

→ Choose types that cannot hold the wrong value.

Stated by [Schema Design](../Schema Design.md).
