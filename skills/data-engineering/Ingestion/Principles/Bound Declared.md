---
type: principle
---

# Bound Declared

**Every input is declared bounded or unbounded before the pipeline reads it.**

A pipeline that cannot say which kind an input is cannot say when it is done, nor what a re-run would redo.

→ Classify each input at read time and record the bound with the load.

Stated by [Ingestion](../Ingestion.md).
Sourced from [Apache Beam: Programming Guide](../Knowledge/Practitioner/beam-programming-guide.md).
