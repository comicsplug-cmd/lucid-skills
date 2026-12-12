---
type: principle
---

# Leakage Watched

**Label leakage is monitored in production pipelines, not only hunted before launch.**

A leaked feature inflates offline metrics and evaporates at serving time, leaving production performance unexplained by any dashboard built from training assumptions.

→ Audit every feature for information unavailable at prediction time, in training and in serving monitoring alike.

Stated by [Deployment and Monitoring](../Deployment and Monitoring.md).
Sourced from [ML Crash Course: Monitoring Pipelines](../Knowledge/Standards/mlcc-monitoring.md).
