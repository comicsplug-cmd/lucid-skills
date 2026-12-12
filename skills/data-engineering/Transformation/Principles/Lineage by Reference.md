---
type: principle
---

# Lineage by Reference

**A model reads its inputs by referring to them, so lineage is the code itself.**

Copied table-name strings break silently when an object moves; references fail loudly at build time.

→ Refer to upstream models and sources by reference, never by copied table-name strings.

Stated by [Transformation](../Transformation.md).
Sourced from [dbt Docs: Models](../Knowledge/Standards/dbt-models.md).
