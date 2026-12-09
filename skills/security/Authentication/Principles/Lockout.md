---
type: principle
---

# Lockout

**Lockout without rate limiting is a weapon against known users.**

An attacker can lock out any account by guessing it deliberately.

→ Rate-limit by account and IP with progressive delay and keep reset tokens single-use and short-lived.

Stated by [Authentication](../Authentication.md).
