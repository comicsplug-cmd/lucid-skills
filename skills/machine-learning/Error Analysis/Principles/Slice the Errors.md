---
type: principle
---

# Slice the Errors

**Aggregate metrics hide the slices where the model fails; errors are analyzed per slice.**

A single number averages a broken slice with healthy ones until the broken slice is the only thing users meet.

→ Cut errors by slice — source, segment, class — until a pattern has an owner who can fix it.

Stated by [Error Analysis](../Error Analysis.md).
Sourced from [ML Crash Course: Monitoring Pipelines](../Knowledge/Standards/mlcc-monitoring.md).
