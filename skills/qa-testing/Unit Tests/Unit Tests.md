---
type: component
domain: qa-testing
---

# Unit Tests

## Principles (5)

- [Assumes](Principles/Assumes.md)
- [Determinism](Principles/Determinism.md)
- [Test 2](Principles/Test 2.md)

- [Equivalence Partitioning](Principles/Equivalence Partitioning.md)
- [Boundary Values](Principles/Boundary Values.md)

## Knowledge

### Standards

- [Google Testing Blog — Test Sizes](Knowledge/Standards/gtest-test-sizes.md)

### Practitioner

- [Google Testing Blog](Knowledge/Practitioner/google-testing.md)
- [The Practical Test Pyramid](Knowledge/Practitioner/fowler-testpyramid.md)

- [Wikipedia: Equivalence Partitioning](Knowledge/Practitioner/wikipedia-equivalence-partitioning.md)

- [Wikipedia: Boundary Value Analysis](Knowledge/Practitioner/wikipedia-boundary-value.md)

## Where this bends

The behaviour is a sequence of interactions — splitting it into one assertion per test removes the ordering that is the requirement.

→ [Google Testing Blog](Knowledge/Practitioner/google-testing.md), [The Practical Test Pyramid](Knowledge/Practitioner/fowler-testpyramid.md)
