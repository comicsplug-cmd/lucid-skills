---
type: principle
---

# Identifiers

**Identifiers change; stable ids do not.**

An email or display name in an audit record breaks the trail when the user renames themselves.

→ Record the actor by immutable id and correlate with a request id shared with application logs.

Stated by [Security Logging](../Security Logging.md).
