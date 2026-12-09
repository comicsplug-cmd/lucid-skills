---
type: component
domain: security
---

# Sessions

## Principles (5)

- [Fixation](Principles/Fixation.md)
- [Identifier](Principles/Identifier.md)
- [Idle-only](Principles/Idle-only.md)
- [Logout](Principles/Logout.md)
- [Signed](Principles/Signed.md)

## Knowledge

### Standards

- [NIST SP 800-63B: Digital Identity Guidelines — Authentication](Knowledge/Standards/nist-800-63b.md)

### Practitioner

- [OWASP Cheat Sheet Series](Knowledge/Practitioner/owasp-cheatsheets.md)

## Where this bends

The token is stateless and the requirement is immediate revocation — a denylist restores the state the design removed, and the choice has to be explicit.

→ [OWASP Cheat Sheet Series](Knowledge/Practitioner/owasp-cheatsheets.md)
