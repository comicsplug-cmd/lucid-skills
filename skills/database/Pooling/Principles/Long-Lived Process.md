---
type: principle
---

# Long-Lived Process

**Serverless breaks the assumption of a long-lived process.**

Each invocation arrives with its own connection and no per-process pool survives to the next.

→ Put a shared pooler in front and treat its size as the real concurrency limit.

Stated by [Pooling](../Pooling.md).
