---
type: component
domain: architecture
---

# Contracts

## Principles (5)

- [Compatibility](Principles/Compatibility.md)
- [Mock](Principles/Mock.md)
- [Presence](Principles/Presence.md)
- [Stated Failure](Principles/Stated Failure.md)
- [Tolerant Reader](Principles/Tolerant Reader.md)

## Knowledge

### Standards

- [ISO/IEC/IEEE 42010:2022 Architecture description](Knowledge/Standards/iso42010.md)
- [AWS Well-Architected Framework](Knowledge/Standards/aws-wa.md)

### Practitioner

- [Martin Fowler's Bliki](Knowledge/Practitioner/fowler-bliki.md)


### Examples

- [Worked example: a contract a consumer can test](Knowledge/Practitioner/example-worked-example-a-contract-a-consumer-can-test.md)

## Where this bends

The consumer's test runs against a mock — it proves the mock, and the provider still breaks.

→ [Martin Fowler's Bliki](Knowledge/Practitioner/fowler-bliki.md)

## Support

A mock proves the mock. Run the contract against the provider in CI, and put
timeout, retry and overload behaviour in the contract rather than in a caller's
assumption.
