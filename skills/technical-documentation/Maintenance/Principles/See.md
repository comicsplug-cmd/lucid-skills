---
type: principle
---

# See

**A change you cannot see is a change you cannot schedule.**

Docs-as-code ties the update to a diff in this repository, but a dependency upgrade or a flag flip changes behaviour without touching a file here, so no review will surface the need.

→ Attach the review trigger to the release or the flag, not only to the file diff.

Stated by [Maintenance](../Maintenance.md).
