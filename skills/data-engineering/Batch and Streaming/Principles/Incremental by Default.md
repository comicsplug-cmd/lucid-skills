---
type: principle
---

# Incremental by Default

**A repeated load processes only what changed since the last successful run.**

Reprocessing everything on every run makes cost grow with history; the change since yesterday is the only new work.

→ Make the incremental path the default load; keep full refresh as the recovery path.

Stated by [Batch and Streaming](../Batch and Streaming.md).
Sourced from [dbt Docs: Incremental Models](../Knowledge/Practitioner/dbt-incremental.md).
