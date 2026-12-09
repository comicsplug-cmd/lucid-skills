---
type: principle
---

# Executable

**An executable example fails in public; a fenced block fails silently.**

A snippet that is compiled or run turns an API change into a build failure, which is the only reliable signal that the page is now wrong.

→ Keep examples in real files executed by CI against the version the docs claim to describe.

Stated by [Maintenance](../Maintenance.md).
