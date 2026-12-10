---
type: component
domain: backend
---

# Pagination

## Principles (4)

- [Cursor](Principles/Cursor.md)
- [Deferred Pagination](Principles/Deferred Pagination.md)
- [Opacity](Principles/Opacity.md)
- [Tie](Principles/Tie.md)

## Knowledge

### Standards

- [AIP-158: Pagination](Knowledge/Standards/aip-158.md)
- [HTTP Semantics](Knowledge/Standards/rfc9110.md)

### Practitioner

- [Hussein Nasser](Knowledge/Practitioner/husseinnasser.md)
- [Martin Fowler's Bliki](Knowledge/Practitioner/fowler-bliki.md)


### Examples

- [Worked example: keyset pagination with a tie-breaker](Knowledge/Practitioner/example-worked-example-keyset-pagination-with-a-tie-breaker.md)

## Where this bends

The sort key is not unique — cursors then skip or repeat rows silently.

→ [Hussein Nasser](Knowledge/Practitioner/husseinnasser.md), [Martin Fowler's Bliki](Knowledge/Practitioner/fowler-bliki.md)

## Support

An ordering with ties is not a position: add a unique column to both the sort
and the token. Keep the token opaque, and make end-of-collection explicit.
