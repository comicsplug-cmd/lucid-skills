---
type: principle
---

# Outliers Handled Early

**Outliers are handled before training, not discovered after it.**

Squared-error training lets a handful of extreme values dominate the loss; the discovery after training costs a retrain the handling before training would not.

→ Detect outliers and skewed distributions in preprocessing; record how each was treated.

Stated by [Features and Data](../Features and Data.md).
Sourced from [ML Crash Course: Working with Numerical Data](../Knowledge/Standards/mlcc-numerical-data.md).
