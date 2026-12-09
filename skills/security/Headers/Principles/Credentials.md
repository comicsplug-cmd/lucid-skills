---
type: principle
---

# Credentials

**Credentials make a wildcard an open door.**

A wildcard origin with credentials is rejected by the browser and sometimes accepted by a proxy.

→ Name the origins, keep the origin in the vary header and drive the allowlist from configuration per environment.

Stated by [Headers](../Headers.md).
