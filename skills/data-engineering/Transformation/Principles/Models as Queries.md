---
type: principle
---

# Models as Queries

**A transformation is a query over declared inputs, saved as a model.**

Transformations living in job scripts and notebooks cannot be reviewed, tested, or re-run; a saved model is all three.

→ Write each transformation as a named model selecting from its inputs; ban writes hidden in jobs around it.

Stated by [Transformation](../Transformation.md).
Sourced from [dbt Docs: Models](../Knowledge/Standards/dbt-models.md).
