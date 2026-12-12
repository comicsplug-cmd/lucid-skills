---
type: principle
---

# Immutable Servers

**Servers are replaced, never repaired in place.**

An immutable server, once deployed, is never modified, merely replaced with a new updated instance — the logical conclusion of treating configuration as code applied to fresh instances rather than drift applied to running ones. Stateful resources are the exception that proves the rule: they get migrations, not patches.

→ Build images, replace instances wholesale, and patch nothing by hand; reserve in-place change for the stateful resources whose replacement would lose data.

Stated by [Iac](../Iac.md).
Sourced from [Martin Fowler: Immutable Server](../Knowledge/Practitioner/fowler-immutable-server.md).
