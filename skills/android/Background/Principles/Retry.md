---
type: principle
---

# Retry

**A retry re-executes from the beginning.**

A worker killed mid-run starts over, so a side effect performed once may be performed twice.

→ Make the worker idempotent before adding retries.

Stated by [Background](../Background.md).
