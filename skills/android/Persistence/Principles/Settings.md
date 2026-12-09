---
type: principle
---

# Settings

**Settings are a small database, not a shortcut.**

SharedPreferences blocks on first read and has no transactional update, so a settings read stalls startup and a multi-key write can land halfway.

→ Use DataStore, where reads are asynchronous and updates are atomic.

Stated by [Persistence](../Persistence.md).
