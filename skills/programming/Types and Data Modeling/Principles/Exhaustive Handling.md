---
type: principle
---

# Exhaustive Handling

**Switching over a closed type names every case.**

An unhandled case does not fail loudly; it falls through silently while the type claimed completeness.

→ Let exhaustiveness checking reject a switch with a missing case.

Stated by [Types and Data Modeling](../Types and Data Modeling.md).
Sourced from [TypeScript Handbook: Narrowing](../Knowledge/Standards/typescript-narrowing.md).
