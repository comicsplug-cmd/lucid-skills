---
type: principle
---

# Risk

**Risk is not distributed evenly across lines.**

A getter and a transaction occupy the same number of lines but not the same capacity to cause harm, and absence is invisible in a diff.

→ Scan for shape, then spend the close read on writes, boundaries, error paths, and what was never written.

Stated by [Reading](../Reading.md).
