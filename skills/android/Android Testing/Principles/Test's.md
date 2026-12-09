---
type: principle
---

# Test's

**A test's layer decides what it can fail on.**

A JVM test of a ViewModel cannot observe an Activity or a platform version, and adding more of them cannot find that class of bug.

→ Keep logic on the JVM and reserve the device matrix for behaviour that needs the platform.

Stated by [Android Testing](../Android Testing.md).
