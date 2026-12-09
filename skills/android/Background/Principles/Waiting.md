---
type: principle
---

# Waiting

**Who is waiting decides which API is legal.**

Work that must start now belongs to a live scope; work that must survive app death belongs to WorkManager.

→ Classify by latency and lifetime before choosing a mechanism, not afterwards.

Stated by [Background](../Background.md).
