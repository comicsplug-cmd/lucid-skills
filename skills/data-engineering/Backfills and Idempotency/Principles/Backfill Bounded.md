---
type: principle
---

# Backfill Bounded

**A backfill is a bounded run over a stated window with the same rules as the daily load.**

A backfill invented as a special script diverges from the daily load, and its output disagrees with what the load would have produced.

→ Run backfills through the normal pipeline over their stated window; no side-door scripts.

Stated by [Backfills and Idempotency](../Backfills and Idempotency.md).
Sourced from [dbt Docs: Snapshots](../Knowledge/Practitioner/dbt-snapshots.md).
