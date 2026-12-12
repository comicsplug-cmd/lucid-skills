---
type: principle
---

# Processed Window

**An incremental load knows the window it already processed and skips it.**

Without a remembered window, recovery after failure means either reprocessing everything or skipping data nobody can name.

→ Track the processed window per source; resume from it after any failure.

Stated by [Backfills and Idempotency](../Backfills and Idempotency.md).
Sourced from [dbt Docs: Incremental Models](../Knowledge/Standards/dbt-incremental.md).
