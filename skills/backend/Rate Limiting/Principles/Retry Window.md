---
type: principle
---

# Retry Window

**A 429 without a retry window invites a tight loop.**

A client told no with no when retries immediately and makes the overload worse.

→ Return Retry-After and the quota headers with every refusal.

Stated by [Rate Limiting](../Rate Limiting.md).
