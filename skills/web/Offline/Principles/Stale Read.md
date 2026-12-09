---
type: principle
---

# Stale Read

**A cached read of a current value is a wrong answer, not a slow one.**

A price or balance shown from yesterday's cache looks authoritative and produces a decision on false data, so the offline path has to refuse.

→ Treat freshness-sensitive reads as network-only and show a stale value only with its timestamp.

Stated by [Offline](../Offline.md).
