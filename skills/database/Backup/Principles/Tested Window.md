---
type: principle
---

# Tested Window

**A window you cannot test is not a window.**

A missing WAL segment silently truncates recovery to the last good segment, and the gap appears at the moment of need.

→ Verify archive continuity and exercise the oldest retained backup.

Stated by [Backup](../Backup.md).
