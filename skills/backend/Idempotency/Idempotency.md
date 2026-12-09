---
type: component
domain: backend
---

# Idempotency

## Principles (4)

- [Key Reuse](Principles/Key Reuse.md)
- [Shared Key Store](Principles/Shared Key Store.md)
- [Stored Response](Principles/Stored Response.md)
- [Unknown Attempt](Principles/Unknown Attempt.md)

## Knowledge

### Standards

- [The Idempotency-Key HTTP Header Field](Knowledge/Standards/idem-draft.md)
- [Problem Details for HTTP APIs](Knowledge/Standards/rfc9457.md)
- [Idempotent requests](Knowledge/Standards/stripe-idem.md)

### Practitioner

- [ByteByteGo](Knowledge/Practitioner/bytebytego.md)
- [Hussein Nasser](Knowledge/Practitioner/husseinnasser.md)

## Where this bends

The key is stored per process — a retry to another instance is a second charge.

→ [ByteByteGo](Knowledge/Practitioner/bytebytego.md), [Hussein Nasser](Knowledge/Practitioner/husseinnasser.md)
