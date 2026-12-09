---
type: principle
---

# Text Sink

**Rendering user content as text removes the sink.**

Interpolation and textContent cannot produce executable markup, while innerHTML and insertAdjacentHTML are the places an injection becomes code.

→ Reserve HTML rendering for content that has been sanitised against an allowlist.

Stated by [Client Security](../Client Security.md).
