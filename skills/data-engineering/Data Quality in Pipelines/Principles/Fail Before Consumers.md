---
type: principle
---

# Fail Before Consumers

**A failed assertion stops the pipeline before the data reaches a consumer.**

Data published past a failed check is trusted by dashboards and decisions until somebody notices; quarantined data costs a delay, published bad data costs the belief in every number.

→ Gate promotion on green assertions; quarantine failing outputs instead of publishing them.

Stated by [Data Quality in Pipelines](../Data Quality in Pipelines.md).
Sourced from [dbt Docs: Data Tests](../Knowledge/Standards/dbt-data-tests.md).
