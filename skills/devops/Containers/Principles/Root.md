---
type: principle
---

# Root

**Root inside a container is root on the host if isolation fails.**

The namespace boundary is the only thing standing between them.

→ Create and use a non-root user and prefer a runtime base with no shell.

Stated by [Containers](../Containers.md).
