---
type: component
domain: qa-testing
---

# Integration

## Principles (3)

- [Dependency](Principles/Dependency.md)
- [Real](Principles/Real.md)
- [Transaction](Principles/Transaction.md)

## Knowledge

### Standards

- none

### Practitioner

- [Google Testing Blog](Knowledge/Practitioner/google-testing.md)
- [Mocks Aren't Stubs](Knowledge/Practitioner/fowler-mocks.md)

- [Wikipedia: Integration Testing](Knowledge/Practitioner/wikipedia-integration-testing.md)

## Where this bends

The real dependency cannot run in the test — a payment provider or a mainframe — and a contract test proves the shape, not the behaviour.

→ [Google Testing Blog](Knowledge/Practitioner/google-testing.md), [Mocks Aren't Stubs](Knowledge/Practitioner/fowler-mocks.md)
