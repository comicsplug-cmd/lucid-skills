---
type: principle
---

# Toolchain

**A toolchain in the final image is a permanent attack surface.**

Compilers and caches carry CVEs and shells even when the application never uses them.

→ Build in one stage and copy only the artifact into the runtime stage.

Stated by [Containers](../Containers.md).
