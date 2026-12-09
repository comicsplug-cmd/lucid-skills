---
type: principle
---

# Escaping

**Escaping is not sanitizing.**

Escaped HTML shows markup as text, which is wrong for a rich-text field that must render.

→ Run user HTML through an allow-list DOM sanitizer after parsing and sanitize on render.

Stated by [Output Encoding](../Output Encoding.md).
