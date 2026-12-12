---
type: principle
---

# Freshness Visible

**An ingestion carries its freshness with it, so stale data fails loudly.**

Stale data loaded silently is trusted silently; the failure surfaces as a wrong decision downstream, far from the load that caused it.

→ Record loaded-at time per source and alert when its age passes the stated threshold.

Stated by [Ingestion](../Ingestion.md).
Sourced from [dbt Docs: Sources](../Knowledge/Standards/dbt-sources.md).
