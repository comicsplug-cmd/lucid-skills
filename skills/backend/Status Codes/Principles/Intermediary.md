---
type: principle
---

# Intermediary

**Intermediaries act on the status before the body is read.**

Caches and generic clients treat a 200 as success regardless of a success: false field.

→ Put the outcome in the status and reserve the body for detail.

Stated by [Status Codes](../Status Codes.md).
