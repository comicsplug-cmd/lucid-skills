---
type: component
domain: architecture
---

# Multi Tenancy

## Principles (5)

- [Filter Forgotten](Principles/Filter Forgotten.md)
- [Isolation Cost](Principles/Isolation Cost.md)
- [Noisy Tenant](Principles/Noisy Tenant.md)
- [Tenant Key](Principles/Tenant Key.md)
- [Tenant Test](Principles/Tenant Test.md)

## Knowledge

### Standards

- [AWS Well-Architected Framework](Knowledge/Standards/aws-wa.md)

### Practitioner

- [Martin Fowler's Bliki](Knowledge/Practitioner/fowler-bliki.md)

## Where this bends

The tenant is resolved from a header — a proxy that strips it merges tenants silently.

→ [Martin Fowler's Bliki](Knowledge/Practitioner/fowler-bliki.md)
