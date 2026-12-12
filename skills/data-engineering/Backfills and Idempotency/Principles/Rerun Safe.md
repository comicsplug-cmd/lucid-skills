---
type: principle
---

# Rerun Safe

**Running a load twice produces the same warehouse as running it once.**

A load that appends on every run turns each retry into duplicate rows, and the retry is exactly what happens after a failure.

→ Key every load so a rerun merges or replaces its rows; never append blindly.

Stated by [Backfills and Idempotency](../Backfills and Idempotency.md).
Sourced from [dbt Docs: Incremental Models](../Knowledge/Standards/dbt-incremental.md).
