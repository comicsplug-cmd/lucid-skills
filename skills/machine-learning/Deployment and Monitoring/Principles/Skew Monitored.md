---
type: principle
---

# Skew Monitored

**Training-serving skew is monitored as a first-class production signal.**

A feature computed one way in training and another in serving silently changes the model users get; nothing in training metrics can see it.

→ Compare serving-time feature values against their training distributions continuously.

Stated by [Deployment and Monitoring](../Deployment and Monitoring.md).
Sourced from [ML Crash Course: Monitoring Pipelines](../Knowledge/Standards/mlcc-monitoring.md).
