---
type: principle
---

# Process

**A process that ignores SIGTERM is killed mid-request.**

The grace period ends with work in flight and the orchestrator sees a clean restart it did not earn.

→ Handle SIGTERM by stopping acceptance and draining, and publish a health check.

Stated by [Containers](../Containers.md).
