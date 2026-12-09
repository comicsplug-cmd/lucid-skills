---
type: principle
---

# Instant

**An instant is not a date.**

One UTC value plus the user's zone determines what the clock says; a bare local datetime is ambiguous the moment the reader travels.

→ Store the instant in UTC with the chosen IANA zone and format at the edge.

Stated by [I18n](../I18n.md).
