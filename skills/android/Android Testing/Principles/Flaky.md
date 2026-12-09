---
type: principle
---

# Flaky

**A flaky test is a defect with an owner.**

A retry hides the condition the suite existed to catch, so the third green run proves nothing.

→ Fix the cause or delete the test; CI retries are not a strategy.

Stated by [Android Testing](../Android Testing.md).
