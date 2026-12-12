---
type: principle
---

# Three Subsets

**Training, validation, and test sets are three subsets with three different jobs.**

One subset doing two jobs corrupts both: a test set used for tuning stops measuring anything but the tuning.

→ Split into training, validation and test sets before fitting; validation guides choices, the test set judges once.

Stated by [Datasets and Splits](../Datasets and Splits.md).
Sourced from [ML Crash Course: Dividing Datasets](../Knowledge/Standards/mlcc-dividing.md).
