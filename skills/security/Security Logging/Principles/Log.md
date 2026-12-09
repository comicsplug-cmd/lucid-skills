---
type: principle
---

# Log

**A log the application can edit is not evidence.**

If the same credentials that run the app can delete the record, an attacker who owns the app owns the history.

→ Write to a separate account with write-only credentials and no delete permission.

Stated by [Security Logging](../Security Logging.md).
